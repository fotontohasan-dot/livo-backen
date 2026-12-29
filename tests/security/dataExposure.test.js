// গোপন মান কোনো পেজ, JSON, এক্সপোর্ট বা socket পে-লোডে পৌঁছায় না; ব্যাকআপের সব কাজে চলতি 2FA কোড লাগে।
jest.mock('express-rate-limit', () => {
  const real = jest.requireActual('express-rate-limit');
  const off = () => (req, res, next) => next();
  return Object.assign(off, real, { rateLimit: off, default: off });
});
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { admin2faCode } = require('../helpers/admin2fa');
const auditLog = require('../../services/auditLog');
const { redactText, redactDetails } = require('../../utils/redactSecrets');

const SECRET_COLUMNS = ['password', 'transaction_password', 'withdraw_pin_hash', 'totp_secret', 'totp_backup_codes', 'reset_token', 'verification_token', 'google_id',
  'key_hash', 'maintenance_bypass_token', 'idempotency_key', 'response_payload', 'gateway_response', 'device_signature', 'device_fingerprint', 'sid'];
const S = (k) => `SENTINEL-${k}-zz`;
let admin; let user; const renders = [];

async function make(role) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('de');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query('UPDATE users SET role=$2, role_key=$3 WHERE username=$1 RETURNING id', [username, role, role === 'admin' ? 'super_admin' : null])).rows[0].id;
  return { agent, token, id, username, post: (p, b) => agent.post(p).set('X-CSRF-Token', token).type('form').send({ _csrf: token, ...b }) };
}

/** টেমপ্লেটে যাওয়া ডেটার সব key ও সব লেখা (গভীরে, req/অ্যাপ অবজেক্ট বাদে) */
function walk(v, hit, seen = new Set(), depth = 0) {
  if (!v || typeof v !== 'object' || seen.has(v) || depth > 6) return;
  seen.add(v);
  for (const [k, x] of Object.entries(v)) {
    if (depth === 0 && ['cache'].includes(k)) continue;
    hit(k, x); walk(x, hit, seen, depth + 1);
  }
}

beforeAll(async () => {
  const { expressApp } = require('../helpers/app');
  const real = expressApp.render.bind(expressApp);
  expressApp.render = (name, opts, cb) => { renders.push([name, opts]); return real(name, opts, cb); };
  admin = await make('admin'); user = await make('user');
  for (const u of [admin, user]) {
    await pool.query(`UPDATE users SET transaction_password=$2, withdraw_pin_hash=$3, reset_token=$4, verification_token=$5, google_id=$6 WHERE id=$1`,
      [u.id, S('txpw'), S('pin'), `${S('reset')}${u.id}`, S('verify'), `${S('google')}${u.id}`]);
    await pool.query(`UPDATE device_sessions SET device_signature=$2 WHERE user_id=$1`, [u.id, S('devsig')]);
    await pool.query(`UPDATE login_logs SET device_signature=$2, device_fingerprint=$3 WHERE user_id=$1`, [u.id, S('devsig'), S('devfp')]);
  }
  await pool.query(`UPDATE users SET totp_secret=$2 WHERE id=$1`, [user.id, S('totp')]);
  await pool.query(`INSERT INTO site_settings (key,value) VALUES ('maintenance_bypass_token',$1) ON CONFLICT (key) DO UPDATE SET value=$1`, [S('bypass')]);
  await pool.query(`INSERT INTO api_keys (key_hash, name, scopes, created_by) VALUES ($1,'DE','{}',$2)`, [`${S('keyhash')}${admin.id}`, admin.id]);
  for (const type of ['deposit', 'withdraw']) for (const status of ['pending', 'approved']) {
    await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, gateway, gateway_response)
      VALUES ($1,$2,'bkash',500,$3,'01711111111',$4,NULL,$5)`, [user.id, type, `DE${type}${status}${user.id}`, status, JSON.stringify({ raw: S('gateway') })]);
  }
  await pool.query(`INSERT INTO admin_logs (admin_id, admin_username, action_type, details) VALUES ($1,'x','DE_TEST',$2)`, [admin.id, `বদল: api_token=${S('logtoken')} ঠিক আছে`]);
  await pool.query(`INSERT INTO audit_logs (actor_type, actor_username, action, category, status, risk_level, details) VALUES ('admin','x','DE_TEST','other','success','low',$1)`,
    [JSON.stringify({ newPassword: S('auditpw'), note: 'দৃশ্যমান' })]);
  await pool.query(`INSERT INTO queue_dead_letter (queue_name, job_id, job_name, job_data, failed_reason, status) VALUES ('q',$3,'j',$1,$2,'dead')`,
    [JSON.stringify({ email: { token: S('jobtoken') }, userId: 5 }), `fail token=${S('jobreason')}`, `de${admin.id}`]);
});
afterAll(() => pool.query(`DELETE FROM site_settings WHERE key='maintenance_bypass_token'`));

const PAGES = [
  ['admin', () => '/admin'], ['admin', () => '/admin/settings'], ['admin', () => '/admin/system-settings'], ['admin', () => '/admin/api-keys'],
  ['admin', () => '/admin/users'], ['admin', () => '/admin/transactions'], ['admin', () => '/admin/activity?action_type=DE_TEST'], ['admin', () => '/admin/queues'],
  ['admin', () => '/admin/login-history'], ['admin', () => '/admin/audit-logs?action=DE_TEST'], ['admin', () => '/admin/activity/export.csv?action_type=DE_TEST'],
  ['admin', () => '/admin/audit-logs/export.csv?action=DE_TEST'], ['admin', () => '/admin/deposits/legacy-disabled'], ['admin', () => '/admin/withdrawals/legacy-disabled'],
  ['admin', () => '/payment/admin/payments'], ['admin', () => '/payment/admin/payments?tab=withdraw'], ['admin', () => '/payment/admin/deposits?method=bkash'],
  ['admin', () => '/admin/backups'], ['admin', () => '/admin/legacy-admins'], ['admin', () => '/api/live-casino/admin/transfers'], ['admin', () => '/api/live-casino/admin/bad-debts?status=all'],
  ...['summary', 'transactions', 'bets', 'bonuses', 'devices', 'notes'].map((t) => ['admin', () => `/admin/users/${user.id}?tab=${t}`]),
  ['user', () => '/profile'], ['user', () => '/profile/security'], ['user', () => '/payment/history'], ['user', () => '/payment/withdraw'], ['user', () => '/profile/login-history']
];
test.each(PAGES.map(([who, p]) => [who, p.toString().replace(/^\(\) => /, ''), p]))('%s %s', async (who, _label, path) => {
  renders.length = 0;
  const r = await (who === 'admin' ? admin : user).agent.get(path()).set('User-Agent', REALISTIC_UA);
  expect(r.status).toBeLessThan(500);
  const body = r.text || (Buffer.isBuffer(r.body) ? r.body.toString() : JSON.stringify(r.body));
  expect(body).not.toMatch(/SENTINEL-/);
  expect(body).not.toMatch(/\$2[aby]\$\d\d\$/);
  // দেখানো না হলেও টেমপ্লেটের হাতে যেন না যায়
  const leaked = new Set();
  for (const [name, opts] of renders) walk(opts, (k, v) => {
    if (typeof v === 'string' && /SENTINEL-|^\$2[aby]\$/.test(v)) leaked.add(`${name}:${k}`);
    if (SECRET_COLUMNS.includes(k) && v && typeof v !== 'function' && k !== 'password') leaked.add(`${name}:${k}`);
  });
  if (!/export|api\/|legacy-disabled/.test(path()) && r.status === 200) expect(renders.length).toBeGreaterThan(0);
  expect([...leaked]).toEqual([]);
});

test('টেমপ্লেট-ডেটা পরীক্ষাটা সত্যিই চলেছে', async () => {
  renders.length = 0;
  await admin.agent.get(`/admin/users/${user.id}`);
  expect(renders.map((r) => r[0])).toContain('admin/user-detail');
});

test('audit log JSON: গোপন ঘর ঢাকা, বাকিটা থাকে', async () => {
  const id = (await pool.query(`SELECT id FROM audit_logs WHERE action='DE_TEST' ORDER BY id DESC LIMIT 1`)).rows[0].id;
  const r = await admin.agent.get(`/admin/audit-logs/${id}.json`);
  expect(r.body.details).toEqual({ newPassword: '[REDACTED]', note: 'দৃশ্যমান' });
});

test('logAdminAction লেখার আগেই ছেঁকে নেয়; সাধারণ লেখা অক্ষত', async () => {
  await auditLog.logAdminAction(admin.id, admin.username, 'DE_WRITE', `ইউজার #5 | password: hunter2, পরিমাণ 500`);
  expect((await pool.query(`SELECT details FROM admin_logs WHERE action_type='DE_WRITE' AND admin_id=$1`, [admin.id])).rows[0].details).toBe('ইউজার #5 | password: [REDACTED], পরিমাণ 500');
  for (const ok of ['PIN রিসেট করা হয়েছে', 'গেম সর্ট (3টি গেম)', 'min_bet: 10 → 20', null]) expect(redactText(ok)).toBe(ok);
  expect(redactText('{"token":"abc","a":1}')).toBe('{"token":[REDACTED],"a":1}');
  expect(redactDetails({ a: [{ otp: '123456' }], b: 2 })).toEqual({ a: [{ otp: '[REDACTED]' }], b: 2 });
});

test('2FA ধাপের পেজ ক্যাশ হয় না', async () => {
  for (const p of ['/admin/2fa/setup', '/admin/2fa/mandatory-setup', '/admin/login/2fa']) {
    expect((await admin.agent.get(p)).headers['cache-control']).toMatch(/no-store/);
  }
});

describe('ব্যাকআপ: কোড ছাড়া কিছুই হয় না', () => {
  const bm = require('../../services/backupManager');
  test('তৈরি, ডাউনলোড, রিস্টোর, ডিলিট — কোড ছাড়া/ভুল কোডে আটকায়; ঠিক কোডে ডাউনলোড হয়; অনুমতি ছাড়া GET ফাইল দেয় না', async () => {
    const rec = await bm.createConfigBackup({ source: 'manual' });
    const spies = ['createDatabaseBackup', 'createConfigBackup', 'restoreBackup', 'deleteBackup', 'getBackupFilePath'].map((f) => jest.spyOn(bm, f));
    for (const code of [undefined, '', '000000']) for (const p of ['create', `${rec.id}/download`, `${rec.id}/restore`, `${rec.id}/delete`]) {
      const r = await admin.post(`/admin/backups/${p}`, { type: 'config', ...(code === undefined ? {} : { twofa_code: code }) });
      expect([r.status, r.headers.location]).toEqual([302, '/admin/backups']);
    }
    for (const s of spies) { expect(s).not.toHaveBeenCalled(); s.mockRestore(); }
    expect((await admin.agent.get(`/admin/backups/${rec.id}/download`)).headers.location).toBe('/admin/backups');
    const ok = await admin.post(`/admin/backups/${rec.id}/download`, { twofa_code: await admin2faCode(admin.id) });
    expect(ok.status).toBe(303);
    for (let i = 0; i < 2; i++) { // ব্রাউজার একই URL আবার চাইলেও ফাইল পায়
      const file = await admin.agent.get(ok.headers.location);
      expect(file.status).toBe(200);
      expect(file.headers['cache-control']).toMatch(/no-store/);
    }
    expect((await admin.post(`/admin/backups/${rec.id}/delete`, { twofa_code: await admin2faCode(admin.id) })).status).toBe(302);
    expect(await bm.getBackupById(rec.id)).toBeNull();
  });
  test('প্রোডাকশনে এনক্রিপশন কী ছাড়া uploads ব্যাকআপ তৈরি হয় না', async () => {
    const old = [process.env.NODE_ENV, process.env.BACKUP_ENCRYPTION_KEY];
    delete process.env.BACKUP_ENCRYPTION_KEY; process.env.NODE_ENV = 'production';
    try { expect((await bm.createUploadsBackup({ source: 'manual' })).status).toBe('failed'); } finally {
      process.env.NODE_ENV = old[0]; if (old[1]) process.env.BACKUP_ENCRYPTION_KEY = old[1];
    }
  });
});

test('live casino: অ্যাডমিনের তালিকায় idempotency_key ও কাঁচা উত্তর যায় না', async () => {
  const wallet = require('../../services/liveCasinoWallet');
  const t = wallet.adminTransfer({ id: 1, transfer_no: 'T1', user_id: 2, status: 'success', idempotency_key: 'k', response_payload: {}, new_column: 'x' });
  expect(t).toEqual({ id: 1, transfer_no: 'T1', user_id: 2, status: 'success' });
});

test('socket: তিনটা সাহায্যকারী শুধু নির্দিষ্ট ঘর পাঠায়', async () => {
  const socket = require('../../services/socket');
  const http = require('http').createServer();
  const io = socket.initSocket(http) || socket.getIo();
  const sent = [];
  const chain = { to: () => chain, emit: (e, p) => { sent.push([e, Object.keys(p).sort()]); } };
  const spies = [jest.spyOn(io, 'to').mockReturnValue(chain), jest.spyOn(io, 'emit').mockImplementation((e, p) => { sent.push([e, Object.keys(p).sort()]); return true; })];
  try {
    socket.emitSupportReply(1, { message: 'm', receiverId: 1, isAdmin: true, password: 'x' });
    socket.emitTickerUpdate({ id: 1, type: 'banner', secret: 'x' });
    await socket.updateLiveScore(0, { score_a: 1, score_b: 2, overs: 3, secret: 'x' });
  } finally { spies.forEach((s) => s.mockRestore()); }
  expect(sent).toEqual([
    ['new_message', ['createdAt', 'fileType', 'fileUrl', 'isAdmin', 'message', 'receiverId', 'senderId']],
    ['new_notice', ['id', 'type', 'updatedAt']],
    ['scoreUpdate', ['matchId', 'overs', 'score_a', 'score_b', 'timestamp']]
  ]);
  await new Promise((r) => { io.close(() => r()); });
});
