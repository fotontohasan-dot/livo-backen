// tests/security/paymentMethods2FA.test.js
// ---------------------------------------------------------------------------
// ডিপোজিট নাম্বার (বিকাশ/নগদ/রকেট/উপায়/… — payment_methods) পরিবর্তনে
// step-up 2FA ও Telegram অ্যালার্ট।
//
// যে ইনভেরিয়েন্টগুলো লক করা হচ্ছে:
//   • যোগ, এডিট, চালু/বন্ধ, ডিলিট — চারটা পথের কোনোটাই অ্যাডমিনের অথেন্টিকেটর
//     (TOTP) কোড বা ব্যাকআপ কোড ছাড়া কিছু বদলায় না;
//   • ভুল কোড, আগে ব্যবহৃত কোড (replay), 2FA চালু না থাকা অ্যাডমিন — সব fail-closed;
//   • ব্যাকআপ কোড একবারই চলে;
//   • ব্যর্থ চেষ্টা audit log-এ যায়, কোড নিজে কোথাও লেখা হয় না;
//   • সফল পরিবর্তনে Telegram-এ 'security' ক্যাটাগরিতে অ্যালার্ট যায়।
// আসল speakeasy TOTP ও আসল bcrypt ব্যবহার করা হয়েছে; শুধু Telegram পাঠানোটা mock।
// ---------------------------------------------------------------------------

jest.mock('../../services/telegramNotify', () => ({
  notifyTelegram: jest.fn().mockResolvedValue({ sent: true })
}));

const speakeasy = require('speakeasy');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { cleanupUsers } = require('../helpers/cleanup');
const { generateBackupCodes, hashBackupCodes } = require('../../services/twofactor');
const secretBox = require('../../utils/secretBox');
const paymentMethods = require('../../services/paymentMethods');
const { notifyTelegram } = require('../../services/telegramNotify');
const { buildPaymentMethodChangeMessage } = require('../../services/telegramNotifications');

const PM = '/payment/admin/payment-methods';
const createdUserIds = [];
const createdMethodIds = [];

let seq = 0;
function testNumber() {
  seq += 1;
  return '018' + String(30000000 + (Date.now() % 1000000) * 10 + seq).slice(-8);
}

async function makeAdmin({ with2FA = true } = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('pm2fa');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123',
    confirmPassword: 'SecurePass123', _csrf: token
  });
  const secret = speakeasy.generateSecret({ length: 20 }).base32;
  const codes = generateBackupCodes(3);
  const r = with2FA
    ? await pool.query(
      `UPDATE users SET role = 'admin', role_key = 'super_admin', totp_secret = $1, totp_enabled = true,
              totp_backup_codes = $2, totp_last_used_step = NULL
        WHERE username = $3 RETURNING id`,
      [secretBox.encrypt(secret), await hashBackupCodes(codes), username])
    : await pool.query(
      `UPDATE users SET role = 'admin', role_key = 'super_admin', totp_secret = NULL, totp_enabled = false
        WHERE username = $1 RETURNING id`, [username]);
  const id = r.rows[0].id;
  createdUserIds.push(id);
  return { agent, id, username, secret, codes };
}

async function csrf(agent) {
  const res = await agent.get(PM);
  return extractCsrfToken(res.text);
}

async function freshCode(admin) {
  await pool.query('UPDATE users SET totp_last_used_step = NULL WHERE id = $1', [admin.id]);
  return speakeasy.totp({ secret: admin.secret, encoding: 'base32' });
}

async function rowByNumber(num) {
  const r = await pool.query('SELECT * FROM payment_methods WHERE account_number = $1', [num]);
  r.rows.forEach((row) => createdMethodIds.push(row.id));
  return r.rows;
}

async function lastStepUpFailure(adminId) {
  const r = await pool.query(
    `SELECT details FROM audit_logs WHERE action = 'ADMIN_2FA_STEPUP_FAILED' AND actor_id = $1
      ORDER BY id DESC LIMIT 1`, [adminId]);
  if (!r.rows[0]) return null;
  const d = r.rows[0].details;
  return typeof d === 'string' ? JSON.parse(d) : d;
}

let admin;

beforeAll(async () => {
  admin = await makeAdmin();
});

beforeEach(() => {
  notifyTelegram.mockClear();
});

afterAll(async () => {
  if (createdMethodIds.length) {
    await pool.query('DELETE FROM payment_methods WHERE id = ANY($1)', [createdMethodIds]);
  }
  await cleanupUsers(createdUserIds);
});

describe('নাম্বার যোগ — 2FA বাধ্যতামূলক', () => {
  test('কোড ছাড়া নাম্বার যোগ হয় না, ব্যর্থতা audit হয়', async () => {
    const num = testNumber();
    const res = await admin.agent.post(PM).type('form')
      .send({ method: 'bkash', account_number: num, status: 'active', _csrf: await csrf(admin.agent) });
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe(PM);
    expect(await rowByNumber(num)).toHaveLength(0);
    const details = await lastStepUpFailure(admin.id);
    expect(details).toMatchObject({ reason: 'missing_code', targetAction: 'PAYMENT_METHOD_CREATE' });
    expect(notifyTelegram).not.toHaveBeenCalled();
  });

  test('ভুল কোডে নাম্বার যোগ হয় না', async () => {
    const num = testNumber();
    const good = await freshCode(admin);
    const wrong = String((Number(good) + 1) % 1000000).padStart(6, '0');
    await admin.agent.post(PM).type('form').send({
      method: 'nagad', account_number: num, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: wrong
    });
    expect(await rowByNumber(num)).toHaveLength(0);
    const details = await lastStepUpFailure(admin.id);
    expect(details.reason).toBe('invalid_code');
    // কোড কখনো audit-এ যায় না
    expect(JSON.stringify(details)).not.toContain(wrong);
  });

  test('সঠিক কোডে নাম্বার যোগ হয় এবং Telegram অ্যালার্ট যায়', async () => {
    const num = testNumber();
    const code = await freshCode(admin);
    await admin.agent.post(PM).type('form').send({
      method: 'rocket', account_number: num, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: code
    });
    const rows = await rowByNumber(num);
    expect(rows).toHaveLength(1);
    expect(rows[0].created_by).toBe(admin.id);

    expect(notifyTelegram).toHaveBeenCalledTimes(1);
    const [text, opts] = notifyTelegram.mock.calls[0];
    expect(opts.category).toBe('security');
    expect(text).toContain('নতুন ডিপোজিট নাম্বার যোগ হয়েছে');
    expect(text).toContain(num);
    expect(text).toContain(admin.username);
    expect(text).not.toContain(code);

    const audit = await pool.query(
      `SELECT details FROM audit_logs WHERE action = 'PAYMENT_METHOD_CREATED' AND actor_id = $1
        ORDER BY id DESC LIMIT 1`, [admin.id]);
    const d = typeof audit.rows[0].details === 'string' ? JSON.parse(audit.rows[0].details) : audit.rows[0].details;
    expect(d.secondFactor).toBe('totp');
  });

  test('একই কোড দ্বিতীয়বার (replay) গ্রহণ হয় না', async () => {
    const code = await freshCode(admin);
    const first = testNumber();
    await admin.agent.post(PM).type('form').send({
      method: 'bkash', account_number: first, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: code
    });
    expect(await rowByNumber(first)).toHaveLength(1);

    const second = testNumber();
    await admin.agent.post(PM).type('form').send({
      method: 'bkash', account_number: second, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: code
    });
    expect(await rowByNumber(second)).toHaveLength(0);
    expect((await lastStepUpFailure(admin.id)).reason).toBe('totp_replay');
  });

  test('ব্যাকআপ কোড কাজ করে, কিন্তু একবারই', async () => {
    const backup = admin.codes[0];
    const a = testNumber();
    await admin.agent.post(PM).type('form').send({
      method: 'upay', account_number: a, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: backup
    });
    expect(await rowByNumber(a)).toHaveLength(1);

    const b = testNumber();
    await admin.agent.post(PM).type('form').send({
      method: 'upay', account_number: b, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: backup
    });
    expect(await rowByNumber(b)).toHaveLength(0);
    expect((await lastStepUpFailure(admin.id)).reason).toBe('invalid_backup_code');
  });

  test('2FA চালু না থাকা অ্যাডমিন নাম্বার যোগ করতে পারেন না (fail-closed)', async () => {
    const no2fa = await makeAdmin({ with2FA: false });
    const num = testNumber();
    await no2fa.agent.post(PM).type('form').send({
      method: 'bkash', account_number: num, status: 'active',
      _csrf: await csrf(no2fa.agent), twofa_code: '123456'
    });
    expect(await rowByNumber(num)).toHaveLength(0);
    expect((await lastStepUpFailure(no2fa.id)).reason).toBe('not_enrolled');
  });

  test('অন্য অ্যাডমিনের কোড দিয়ে কাজ হয় না', async () => {
    const other = await makeAdmin();
    const num = testNumber();
    await admin.agent.post(PM).type('form').send({
      method: 'bkash', account_number: num, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: await freshCode(other)
    });
    // দুই সিক্রেটের কোড কাকতালীয়ভাবে মিলে যাওয়ার সম্ভাবনা ~১০⁻⁶ — নগণ্য
    expect(await rowByNumber(num)).toHaveLength(0);
  });
});

describe('এডিট, চালু/বন্ধ, ডিলিট — 2FA বাধ্যতামূলক', () => {
  // আলাদা অ্যাডমিন — ভুল-কোড limiter (প্রতি অ্যাডমিন ৮টা ব্যর্থতা/১৫ মিনিট)
  // আগের describe-এর ব্যর্থ চেষ্টাগুলোর সাথে যোগ না হয়।
  let admin;
  let rec;
  beforeAll(async () => {
    admin = await makeAdmin();
  });
  beforeEach(async () => {
    rec = await paymentMethods.create({ method: 'bkash', accountNumber: testNumber() }, admin.id);
    createdMethodIds.push(rec.id);
  });

  test('কোড ছাড়া নাম্বার পরিবর্তন হয় না', async () => {
    await admin.agent.post(`${PM}/${rec.id}/update`).type('form').send({
      method: 'bkash', account_number: testNumber(), status: 'active', _csrf: await csrf(admin.agent)
    });
    const row = await paymentMethods.getById(rec.id);
    expect(row.account_number).toBe(rec.account_number);
    expect(notifyTelegram).not.toHaveBeenCalled();
  });

  test('সঠিক কোডে পরিবর্তন হয়, Telegram-এ আগের ও নতুন নাম্বার যায়', async () => {
    const newNum = testNumber();
    await admin.agent.post(`${PM}/${rec.id}/update`).type('form').send({
      method: 'bkash', account_number: newNum, status: 'active',
      _csrf: await csrf(admin.agent), twofa_code: await freshCode(admin)
    });
    expect((await paymentMethods.getById(rec.id)).account_number).toBe(newNum);
    expect(notifyTelegram).toHaveBeenCalledTimes(1);
    const [text] = notifyTelegram.mock.calls[0];
    expect(text).toContain('ডিপোজিট নাম্বার পরিবর্তন হয়েছে');
    expect(text).toContain(rec.account_number);
    expect(text).toContain(newNum);
  });

  test('কোড ছাড়া চালু/বন্ধ হয় না; কোড দিলে হয়', async () => {
    await admin.agent.post(`${PM}/${rec.id}/status`).type('form')
      .send({ status: 'inactive', _csrf: await csrf(admin.agent) });
    expect((await paymentMethods.getById(rec.id)).status).toBe('active');

    await admin.agent.post(`${PM}/${rec.id}/status`).type('form')
      .send({ status: 'inactive', _csrf: await csrf(admin.agent), twofa_code: await freshCode(admin) });
    expect((await paymentMethods.getById(rec.id)).status).toBe('inactive');
    expect(notifyTelegram).toHaveBeenCalledTimes(1);
  });

  test('কোড ছাড়া ডিলিট হয় না; কোড দিলে হয় এবং Telegram অ্যালার্ট যায়', async () => {
    await admin.agent.post(`${PM}/${rec.id}/delete`).type('form')
      .send({ _csrf: await csrf(admin.agent), twofa_code: '000000x' });
    expect(await paymentMethods.getById(rec.id)).not.toBeNull();

    await admin.agent.post(`${PM}/${rec.id}/delete`).type('form')
      .send({ _csrf: await csrf(admin.agent), twofa_code: await freshCode(admin) });
    expect(await paymentMethods.getById(rec.id)).toBeNull();
    expect(notifyTelegram).toHaveBeenCalledTimes(1);
    const [text] = notifyTelegram.mock.calls[0];
    expect(text).toContain('ডিপোজিট নাম্বার ডিলিট হয়েছে');
    expect(text).toContain(rec.account_number);
  });
});

describe('ব্রুট-ফোর্স সীমা', () => {
  test('৮টা ভুল কোডের পর সঠিক কোডেও ১৫ মিনিট কাজ আটকে থাকে', async () => {
    const victim = await makeAdmin();
    for (let i = 0; i < 8; i++) {
      await victim.agent.post(PM).type('form').send({
        method: 'bkash', account_number: testNumber(), status: 'active',
        _csrf: await csrf(victim.agent), twofa_code: 'abcdef'
      });
    }
    const num = testNumber();
    const res = await victim.agent.post(PM).type('form').send({
      method: 'bkash', account_number: num, status: 'active',
      _csrf: await csrf(victim.agent), twofa_code: await freshCode(victim)
    });
    expect(res.status).toBe(302);
    expect(await rowByNumber(num)).toHaveLength(0);
  });
});

describe('অ্যাডমিন পেজ', () => {
  // মালিকের নির্দেশ: উপরে আলাদা একটা বক্স নয় — কোডের ঘর বাটনের পাশেই
  // (যোগ করার ফর্মে "যোগ" বাটনের পাশে, প্রতিটা নাম্বারের সারিতে আপডেট/চালু-বন্ধ/ডিলিট বাটনের পাশে)
  test('2FA কোডের ঘর প্রতিটা বাটনের পাশে, উপরে আলাদা বক্স নেই', async () => {
    const rec = await paymentMethods.create({ method: 'bkash', accountNumber: testNumber() }, admin.id);
    const res = await admin.agent.get(PM);
    expect(res.status).toBe(200);
    expect(res.text).not.toContain('id="pm-2fa-code"');
    expect(res.text).toContain('/js/views/payment-admin-2fa.js');
    const create = res.text.split('class="pm-create-form"')[1].split('</form>')[0];
    expect(create).toMatch(/name="twofa_code"[^>]*data-pm-2fa-input/);
    const row = res.text.split(`/payment/admin/payment-methods/${rec.id}/update`)[1].split('</tr>')[0];
    expect(row).toMatch(/data-pm-2fa-row/);
    expect((row.match(/name="twofa_code"[^>]*data-pm-2fa-target/g) || []).length).toBe(3);
    await paymentMethods.remove(rec.id, admin.id).catch(() => {});
  });
});

describe('Telegram মেসেজ বিল্ডার', () => {
  test('HTML escape করে এবং অজানা action-এ null দেয়', () => {
    const text = buildPaymentMethodChangeMessage({
      action: 'created',
      after: { id: 7, method: 'bkash', account_number: '01700000000', account_name: '<b>x</b>', status: 'active', account_type: 'agent' },
      actor: { id: 1, username: 'adm<in>' },
      ip: '1.2.3.4',
      secondFactor: 'totp'
    });
    expect(text).toContain('&lt;b&gt;x&lt;/b&gt;');
    expect(text).toContain('adm&lt;in&gt;');
    expect(text).toContain('#PM7');
    expect(text).toContain('অথেন্টিকেটর কোড');
    expect(buildPaymentMethodChangeMessage({ action: 'nope' })).toBeNull();
  });
});
