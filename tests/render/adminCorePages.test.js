// tests/render/adminCorePages.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন রিডিজাইন ধাপ ৪ — মূল পেজ: পেমেন্ট অনুমোদন, ইউজার বিস্তারিত,
// গেম প্রোভাইডার, বেট। আসল অ্যাপ আর ডাটাবেসে।
// ---------------------------------------------------------------------------

const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const { cleanupUsers } = require('../helpers/cleanup');
const bn = require('../../locales/bn.json');

const createdUserIds = [];
afterAll(async () => { await cleanupUsers(createdUserIds); });

async function makeUser(role) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('core');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  if (role) await pool.query('UPDATE users SET role=$1, role_key=$3 WHERE username=$2', [role, username, role === 'admin' ? 'super_admin' : null]);
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  createdUserIds.push(id);
  if (role === 'admin') await confirmAdmin2FA(agent, id);
  return { agent, id, username };
}
async function csrf(agent, path) {
  const res = await agent.get(path);
  return (/<meta name="csrf-token" content="([^"]*)"/.exec(res.text) || [])[1];
}

let admin, player;
beforeAll(async () => {
  admin = await makeUser('admin');
  player = await makeUser(null);
});

describe('পেমেন্ট অনুমোদন', () => {
  let depId, wdId;
  beforeAll(async () => {
    depId = (await pool.query(
      "INSERT INTO payment_requests (user_id, type, method, amount, status, transaction_id) VALUES ($1,'deposit','bkash',1500,'pending','TRXCORE1') RETURNING id",
      [player.id])).rows[0].id;
    wdId = (await pool.query(
      "INSERT INTO payment_requests (user_id, type, method, amount, status, account_number) VALUES ($1,'withdraw','nagad',700,'pending','01700000000') RETURNING id",
      [player.id])).rows[0].id;
  });

  test('ডিপোজিট ট্যাবে শুধু ডিপোজিট, কার্ডে অনুমোদন/বাতিল, TrxID কপি, মেথড লোগো', async () => {
    const res = await admin.agent.get('/payment/admin/payments?tab=deposit');
    expect(res.status).toBe(200);
    expect(res.text).toContain(`data-pr-id="${depId}"`);
    expect(res.text).not.toContain(`data-pr-id="${wdId}"`);
    expect(res.text).toContain(`action="/payment/admin/approve/${depId}"`);
    expect(res.text).toContain(`action="/payment/admin/reject/${depId}"`);
    expect(res.text).toContain('data-copy="TRXCORE1"');
    expect(res.text).toContain('/images/bkash.png');
    expect(res.text).toContain('+৳1,500');
  });

  test('উত্তোলন ট্যাবে উত্তোলন, পরিমাণ লাল − চিহ্নে', async () => {
    const res = await admin.agent.get('/payment/admin/payments?tab=withdraw');
    expect(res.text).toContain(`data-pr-id="${wdId}"`);
    expect(res.text).not.toContain(`data-pr-id="${depId}"`);
    expect(res.text).toMatch(/ui-money ui-money--out ui-money--lg">−৳700/);
  });

  test('?format=json — লাইভ হালনাগাদের জন্য অপেক্ষমাণ অনুরোধ', async () => {
    const res = await admin.agent.get('/payment/admin/payments?tab=deposit&format=json');
    expect(res.body.success).toBe(true);
    expect(res.body.requests.map((r) => r.id)).toContain(depId);
    expect(res.body.requests.every((r) => r.type === 'deposit' && r.status === 'pending')).toBe(true);
  });

  test('বাতিলের কারণ অডিট লগে যায়, আর একই ট্যাবে ফেরে', async () => {
    const token = await csrf(admin.agent, '/payment/admin/payments?tab=withdraw');
    const res = await admin.agent.post(`/payment/admin/reject/${wdId}`).type('form')
      .send({ _csrf: token, reason: 'নম্বর মেলেনি' });
    expect(res.status).toBe(302);
    expect(res.headers.location).toBe('/payment/admin/payments?tab=withdraw');
    const a = await pool.query(
      "SELECT details FROM audit_logs WHERE action='PAYMENT_REJECTED' AND details->>'requestId' = $1 ORDER BY id DESC LIMIT 1", [String(wdId)]);
    expect(a.rows[0].details.reason).toBe('নম্বর মেলেনি');
  });
});

describe('ইউজার বিস্তারিত', () => {
  test.each(['summary', 'transactions', 'bets', 'bonuses', 'devices', 'notes'])('ট্যাব %s খোলে এবং সক্রিয় চিহ্নিত', async (tab) => {
    const res = await admin.agent.get(`/admin/users/${player.id}?tab=${tab}`);
    expect(res.status).toBe(200);
    expect(res.text).toMatch(new RegExp(`class="ui-tab is-active" href="/admin/users/${player.id}\\?tab=${tab}"`));
  });

  test('প্রোফাইল কার্ড: নাম, VIP, KYC, ব্যালেন্স, ঝুঁকি; দ্রুত কাজ', async () => {
    const res = await admin.agent.get(`/admin/users/${player.id}`);
    expect(res.text).toContain(player.username);
    expect(res.text).toContain('VIP ');
    expect(res.text).toContain(bn.aud_balance);
    expect(res.text).toContain(bn.aud_risk);
    for (const k of ['aud_adjust_balance', 'aud_send_notification', 'aud_password_reset', 'aud_ban']) expect(res.text).toContain(bn[k]);
  });

  test('নোট সেভ হয় (admin_note), নোট ট্যাবে ফেরে', async () => {
    const token = await csrf(admin.agent, `/admin/users/${player.id}?tab=notes`);
    const res = await admin.agent.post(`/admin/users/${player.id}/note`).type('form').send({ _csrf: token, note: 'ফোনে কথা হয়েছে' });
    expect(res.headers.location).toBe(`/admin/users/${player.id}?tab=notes`);
    const r = await pool.query('SELECT admin_note FROM users WHERE id=$1', [player.id]);
    expect(r.rows[0].admin_note).toBe('ফোনে কথা হয়েছে');
    const page = await admin.agent.get(`/admin/users/${player.id}?tab=notes`);
    expect(page.text).toContain('ফোনে কথা হয়েছে');
  });

  test('একজন ইউজারকে নোটিফিকেশন পাঠানো যায়', async () => {
    const token = await csrf(admin.agent, `/admin/users/${player.id}`);
    await admin.agent.post(`/admin/users/${player.id}/notify`).type('form')
      .send({ _csrf: token, title: 'Core test', message: 'hello from admin' });
    const r = await pool.query("SELECT title, message FROM notifications WHERE user_id=$1 AND title='Core test'", [player.id]);
    expect(r.rows.length).toBe(1);
  });

  test('নোট/নোটিফিকেশন permission ছাড়া চলে না', async () => {
    const outsider = await makeUser(null);
    const res = await outsider.agent.post(`/admin/users/${player.id}/note`).type('form').send({ note: 'x' });
    expect([302, 403]).toContain(res.status);
    const r = await pool.query('SELECT admin_note FROM users WHERE id=$1', [player.id]);
    expect(r.rows[0].admin_note).not.toBe('x');
  });
});

describe('গেম প্রোভাইডার ও বেট', () => {
  test('প্রোভাইডার: প্রতিটার কার্ড, অবস্থা, সেটআপ বাকি হলে "সেটআপ করুন"', async () => {
    const res = await admin.agent.get('/admin/games/providers');
    expect(res.status).toBe(200);
    expect(res.text).toMatch(/class="ui-card aprv-card aprv-card--(live|setup|error)"/);
    expect(res.text).toContain(bn.adm_prv_last_sync);
    if (res.text.includes('aprv-card--setup')) expect(res.text).toContain(bn.adm_prv_do_setup);
  });

  test('বেট: ফিল্টার চিপ, টেবিল (মোবাইলে কার্ড), পেজিনেশনের ফিল্টার বজায়', async () => {
    const res = await admin.agent.get('/admin/bets?status=won');
    expect(res.status).toBe(200);
    expect(res.text).toMatch(/<a class="ui-chip is-active" href="\/admin\/bets\?status=won"/);
    expect(res.text).toContain('ui-table ui-table--cards');
  });

  test('সব খেলার বাজি: Panda চলমান, DB Live জয় — তালিকায়, পেন্ডিং ফিল্টারে ও ইউজারের পাতায়', async () => {
    const tx = `core${player.id}`;
    const before = await require('../../services/betHistory').getAllBets({ status: 'pending' });
    await pool.query(
      `INSERT INTO provider_transactions (provider, provider_tx_id, user_id, type, amount, balance_before, balance_after, status)
       VALUES ('panda_sports', $1, $2, 'debit', 153.25, 0, 0, 'completed')`, [`pt:${tx}`, player.id]);
    await pool.query(
      `INSERT INTO live_bet_records (bet_id, user_id, login_name, game_type_name, game_kind, bet_amount, valid_bet_amount, net_amount, is_settled, bet_time, raw)
       VALUES ($1, $2, 'x', '经典百家乐', 'baccarat', 27.75, 27.75, 27.75, true, NOW(), '{}')`, [tx, player.id]);
    try {
      const after = await require('../../services/betHistory').getAllBets({ status: 'pending' });
      expect(after.pending - before.pending).toBe(1);
      expect(after.pendingStake - before.pendingStake).toBeCloseTo(153.25);
      expect(after.items[0]).toMatchObject({ username: player.username, provider: 'panda_sports', stake: 153.25, status: 'pending' });

      const list = await admin.agent.get('/admin/bets');
      for (const x of ['Panda Sports', 'DB Live', 'Baccarat', '153.25', '27.75', '55.50', player.username]) expect(list.text).toContain(x);
      const pending = await admin.agent.get('/admin/bets?status=pending');
      expect(pending.text).toContain('153.25');
      expect(pending.text).not.toContain('27.75');
      const user = await admin.agent.get(`/admin/users/${player.id}?tab=bets`);
      for (const x of ['153.25', 'Baccarat', '27.75']) expect(user.text).toContain(x);
      expect(list.text + user.text).not.toContain('Invalid Date');
    } finally {
      await pool.query('DELETE FROM provider_transactions WHERE provider_tx_id = $1', [`pt:${tx}`]);
      await pool.query('DELETE FROM live_bet_records WHERE bet_id = $1', [tx]);
    }
  });
});
