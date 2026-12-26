// tests/integration/adminResetCode.test.js
// অ্যাডমিন-মাধ্যমে পাসওয়ার্ড রিসেট কোড (services/passwordResetCodes.js, routes/auth.js, routes/admin.js)
//   ১. /forgot-password → মেয়াদি কোড DB-তে (হ্যাশ + এনক্রিপ্টেড), প্লেইন কোড কোথাও নেই
//   ২. অ্যাডমিন revealCode() দিয়ে কোড দেখেন
//   ৩. /reset-password/code → কোড যাচাই করে পাসওয়ার্ড বদল, কোড single-use, ভুল চেষ্টায় লক

const { pool } = require('../../db');
const passwordHash = require('../../services/passwordHash');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const resetCodes = require('../../services/passwordResetCodes');

const PASSWORD = 'SecurePass123';
const NEW_PASSWORD = 'BrandNewPass456';

async function registerUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('rc');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
  const r = await pool.query('SELECT id FROM users WHERE username = $1', [username]);
  return { username, id: r.rows[0].id };
}

// /forgot-password এখন সরাসরি পাসওয়ার্ড বদলায় (tests/integration/directPasswordReset.test.js);
// অ্যাডমিন-কোড অনুরোধ এখন /reset-password/code পাতার সাপোর্ট-বার্তা বা অ্যাডমিন থেকে আসে — তাই সার্ভিস সরাসরি।
async function requestReset(identifier) {
  const user = await resetCodes.findUserByIdentifier(identifier);
  if (user) await resetCodes.createRequest(user.id, {});
  return { status: 200, text: '' };
}

async function waitForPending(userId) {
  for (let i = 0; i < 50; i++) {
    const r = await pool.query(
      `SELECT * FROM password_reset_requests WHERE user_id = $1 AND status = 'pending'`, [userId]);
    if (r.rows[0]) return r.rows[0];
    await new Promise((res) => setTimeout(res, 100));
  }
  throw new Error('pending reset request তৈরি হয়নি');
}

async function submitCode(identifier, code, password = NEW_PASSWORD) {
  const a = await getCsrfAgent('/reset-password/code');
  return a.agent.post('/reset-password/code').set('User-Agent', REALISTIC_UA).type('form')
    .send({ identifier, code, password, confirmPassword: password, _csrf: a.token });
}

async function passwordIs(userId, plain) {
  const r = await pool.query('SELECT password FROM users WHERE id = $1', [userId]);
  return passwordHash.verify(plain, r.rows[0].password);
}

describe('অ্যাডমিন-মাধ্যমে পাসওয়ার্ড রিসেট কোড', () => {
  test('অনুরোধে কোড তৈরি হয়; DB-তে শুধু হ্যাশ ও এনক্রিপ্টেড রূপ থাকে', async () => {
    const u = await registerUser();
    const res = await requestReset(u.username);
    expect(res.status).toBe(200);

    const row = await waitForPending(u.id);
    const { code } = await resetCodes.revealCode(row.id, null);
    const plain = resetCodes.normalizeCode(code);
    expect(plain).toMatch(/^[A-HJKMNP-Z2-9]{8}$/);
    expect(row.code_hash).not.toContain(plain);
    expect(row.code_encrypted).not.toContain(plain);
    expect(row.code_hash).toBe(resetCodes.hashCode(u.id, plain));
    expect(new Date(row.expires_at).getTime()).toBeGreaterThan(Date.now() + 9 * 60 * 1000);
  });

  test('মেয়াদ থাকতে আবার অনুরোধ করলে আগের কোডটাই থাকে (অ্যাডমিনের দেওয়া কোড বাতিল হয় না)', async () => {
    const u = await registerUser();
    await requestReset(u.username);
    const first = await waitForPending(u.id);
    await requestReset(u.username);
    await new Promise((res) => setTimeout(res, 300));
    const all = await pool.query('SELECT id FROM password_reset_requests WHERE user_id = $1', [u.id]);
    expect(all.rows.map((r) => r.id)).toEqual([first.id]);
  });

  test('সঠিক কোডে পাসওয়ার্ড বদলায়, কোড একবারই চলে, ড্যাশসহ/ছোট হাতের কোডও চলে', async () => {
    const u = await registerUser();
    await requestReset(u.username);
    const row = await waitForPending(u.id);
    const { code } = await resetCodes.revealCode(row.id, null);

    const ok = await submitCode(u.username, code.toLowerCase());
    expect(ok.status).toBe(302);
    expect(ok.headers.location).toBe('/login');
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);

    const st = await pool.query('SELECT status, used_at FROM password_reset_requests WHERE id = $1', [row.id]);
    expect(st.rows[0].status).toBe('used');
    expect(st.rows[0].used_at).not.toBeNull();

    // রিপ্লে — একই কোডে আবার বদলানো যায় না
    const replay = await submitCode(u.username, code, 'AnotherPass789');
    expect(replay.headers.location).not.toBe('/login');
    expect(await passwordIs(u.id, NEW_PASSWORD)).toBe(true);

    const audit = await pool.query(
      `SELECT 1 FROM audit_logs WHERE action = 'PASSWORD_RESET_COMPLETED' AND actor_id = $1`, [u.id]);
    expect(audit.rows.length).toBeGreaterThan(0);
  });

  test('অন্য ইউজারের কোড দিয়ে এই ইউজারের পাসওয়ার্ড বদলানো যায় না', async () => {
    const a = await registerUser();
    const b = await registerUser();
    await requestReset(a.username);
    await requestReset(b.username);
    const ra = await waitForPending(a.id);
    await waitForPending(b.id);
    const { code: codeA } = await resetCodes.revealCode(ra.id, null);

    const res = await submitCode(b.username, codeA);
    expect(res.headers.location).not.toBe('/login');
    expect(await passwordIs(b.id, PASSWORD)).toBe(true);
  });

  test('৫টি ভুল চেষ্টায় কোড লক হয়, তারপর সঠিক কোডও চলে না', async () => {
    const u = await registerUser();
    await requestReset(u.username);
    const row = await waitForPending(u.id);
    const { code } = await resetCodes.revealCode(row.id, null);

    for (let i = 0; i < resetCodes.MAX_ATTEMPTS; i++) {
      await resetCodes.redeem({ identifier: u.username, code: 'ZZZZZZZZ', password: 'BrandNewPass456', hashPassword: async () => 'x' });
    }
    const st = await pool.query('SELECT status, attempts FROM password_reset_requests WHERE id = $1', [row.id]);
    expect(st.rows[0].status).toBe('locked');
    expect(st.rows[0].attempts).toBe(resetCodes.MAX_ATTEMPTS);

    const res = await submitCode(u.username, code);
    expect(res.headers.location).not.toBe('/login');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('মেয়াদোত্তীর্ণ কোড চলে না এবং অ্যাডমিনকেও আর দেখানো হয় না', async () => {
    const u = await registerUser();
    await requestReset(u.username);
    const row = await waitForPending(u.id);
    const { code } = await resetCodes.revealCode(row.id, null);
    await pool.query(`UPDATE password_reset_requests SET expires_at = NOW() - INTERVAL '1 minute' WHERE id = $1`, [row.id]);

    expect((await resetCodes.revealCode(row.id, null)).ok).toBe(false);
    const res = await submitCode(u.username, code);
    expect(res.headers.location).toBe('/forgot-password');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('অ্যাডমিন বাতিল করলে কোড আর চলে না', async () => {
    const u = await registerUser();
    await requestReset(u.username);
    const row = await waitForPending(u.id);
    const { code } = await resetCodes.revealCode(row.id, null);
    expect(await resetCodes.cancelRequest(row.id, null)).not.toBeNull();

    const res = await submitCode(u.username, code);
    expect(res.headers.location).not.toBe('/login');
    expect(await passwordIs(u.id, PASSWORD)).toBe(true);
  });

  test('অ্যাডমিন পাতা: তালিকায় অনুরোধ দেখায়, "কোড দেখুন" কোড দেখায় ও অডিট লগ লেখে, বাতিল কাজ করে', async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const adminName = uniqueUsername('adm');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username: adminName, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token });
    await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE username = $1", [adminName]);
    await confirmAdmin2FA(agent, (await pool.query('SELECT id FROM users WHERE username = $1', [adminName])).rows[0].id);

    const u = await registerUser();
    await requestReset(u.username);
    const row = await waitForPending(u.id);

    const list = await agent.get('/admin/password-resets');
    expect(list.status).toBe(200);
    expect(list.text).toContain(u.username);
    expect(list.text).toContain(`/admin/password-resets/${row.id}/reveal`);

    const csrf = (list.text.match(/name="_csrf" value="([^"]+)"/) || [])[1] || token;
    const shown = await agent.post(`/admin/password-resets/${row.id}/reveal`).type('form').send({ _csrf: csrf });
    expect(shown.status).toBe(200);
    const m = shown.text.match(/([A-HJKMNP-Z2-9]{4}-[A-HJKMNP-Z2-9]{4})/);
    expect(m).not.toBeNull();
    expect(resetCodes.hashCode(u.id, m[1])).toBe(row.code_hash);
    const logged = await pool.query(
      `SELECT 1 FROM admin_logs WHERE action_type = 'PASSWORD_RESET_CODE_REVEALED' AND admin_username = $1`, [adminName]);
    expect(logged.rows.length).toBe(1);

    // রেজিস্টার করা নম্বরে এক-চাপে পাঠানোর লিংক — কোডসহ
    const phoneRow = await pool.query('SELECT phone FROM users WHERE id = $1', [u.id]);
    const intl = resetCodes.toIntlPhone(phoneRow.rows[0].phone);
    expect(shown.text).toContain(`https://wa.me/${intl}?text=`);
    expect(shown.text).toContain(encodeURIComponent(m[1]));

    // সাপোর্ট যোগাযোগ: ভুল মান সেভ হয় না, সঠিক মান সেভ হয়ে রিসেট পাতায় বাটন হিসেবে আসে
    const bad = await agent.post('/admin/password-resets/support').type('form')
      .send({ _csrf: csrf, support_telegram_url: 'https://evil.example/x', support_whatsapp: '' });
    expect(bad.headers.location).toContain('support=invalid');
    const good = await agent.post('/admin/password-resets/support').type('form')
      .send({ _csrf: csrf, support_telegram_url: '@bet420_help', support_whatsapp: '01712345678' });
    expect(good.headers.location).toContain('support=saved');
    const saved = await pool.query(
      "SELECT key, value FROM site_settings WHERE key IN ('support_telegram_url','support_whatsapp') ORDER BY key");
    expect(saved.rows).toEqual([
      { key: 'support_telegram_url', value: 'https://t.me/bet420_help' },
      { key: 'support_whatsapp', value: '8801712345678' }
    ]);
    const pub = await getCsrfAgent('/reset-password/code');
    const page = await pub.agent.get('/reset-password/code');
    expect(page.text).toContain('href="https://t.me/bet420_help"');
    expect(page.text).toContain('https://wa.me/8801712345678?text=');

    const cancel = await agent.post(`/admin/password-resets/${row.id}/cancel`).type('form').send({ _csrf: csrf });
    expect(cancel.status).toBe(302);
    const st = await pool.query('SELECT status FROM password_reset_requests WHERE id = $1', [row.id]);
    expect(st.rows[0].status).toBe('cancelled');
  });

  test('রিসেট পাতা থেকে সাপোর্টে বার্তা: সেটিং ছাড়াই ফর্ম থাকে, বার্তা অনুরোধে জমা হয়, স্প্যাম আটকায়', async () => {
    const u = await registerUser();
    const pub = await getCsrfAgent('/reset-password/code');
    const page = await pub.agent.get('/reset-password/code');
    expect(page.text).toContain('action="/forgot-password/message"');

    const send = (message, extra = {}) => pub.agent.post('/forgot-password/message').set('User-Agent', REALISTIC_UA)
      .type('form').send({ identifier: u.username, message, _csrf: pub.token, ...extra });
    const r1 = await send('পাসওয়ার্ড ভুলে গেছি <b>x</b>');
    expect(r1.status).toBe(302);
    expect(r1.headers.location).toBe(`/reset-password/code?u=${encodeURIComponent(u.username)}`);
    const row = await waitForPending(u.id);
    let note;
    for (let i = 0; i < 30 && !note; i++) {
      note = (await pool.query('SELECT user_note FROM password_reset_requests WHERE id = $1', [row.id])).rows[0].user_note;
      if (!note) await new Promise((res) => setTimeout(res, 100));
    }
    expect(note).toContain('পাসওয়ার্ড ভুলে গেছি <b>x</b>');

    // ৬০ সেকেন্ডের মধ্যে দ্বিতীয় বার্তা জমা হয় না
    await send('আবার');
    await new Promise((res) => setTimeout(res, 400));
    const after = (await pool.query('SELECT user_note FROM password_reset_requests WHERE id = $1', [row.id])).rows[0].user_note;
    expect(after).not.toContain('আবার');

    // honeypot ভরা হলে কিছুই জমা হয় না, কিন্তু উত্তর একই
    const other = await registerUser();
    const bot = await pub.agent.post('/forgot-password/message').set('User-Agent', REALISTIC_UA).type('form')
      .send({ identifier: other.username, message: 'spam', website: 'x', _csrf: pub.token });
    expect(bot.status).toBe(302);
    await new Promise((res) => setTimeout(res, 300));
    const none = await pool.query('SELECT 1 FROM password_reset_requests WHERE user_id = $1', [other.id]);
    expect(none.rows.length).toBe(0);
  });

  test('no-referrer পাতার ফর্ম অন্য ঠিকানায় গেলেও চলে (ব্রাউজার Origin: null পাঠায়); বাইরের সাইট আটকায়', async () => {
    const pub = await getCsrfAgent('/reset-password/code');
    const send = (path, site, token = pub.token) => pub.agent.post(path).set('User-Agent', REALISTIC_UA).set('Origin', 'null').set('Sec-Fetch-Site', site)
      .type('form').send({ identifier: 'nobody_here', message: 'x', _csrf: token });
    expect((await send('/forgot-password/message', 'same-origin')).status).toBe(302);
    expect((await send('/forgot-password/message', 'cross-site')).status).toBe(403);
    expect((await send('/forgot-password/message', 'same-origin', 'bad')).status).toBe(403);
    expect((await send('/logout', 'same-origin')).status).toBe(302); // এজেন্ট-অ্যাকাউন্টের পাতা থেকে লগআউট
    expect((await send('/forgot-password', 'same-origin')).status).toBe(403);
  });

  test('অ্যাডমিন পাতা লগইন ছাড়া খোলে না', async () => {
    const a = await getCsrfAgent('/login');
    const res = await a.agent.get('/admin/password-resets');
    expect([302, 401, 403]).toContain(res.status);
  });
});
