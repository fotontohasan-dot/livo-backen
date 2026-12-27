// middleware/gatewayBans.js
// সামনে Rust সার্ভার থাকলে (server-rs) সে এখান থেকে ব্লক করা IP-র তালিকা নেয় এবং নিজেই আটকায়।
// টোকেনটা Rust প্রতি চালুতে নতুন বানিয়ে Node-কে দেয়। Rust সামনে না থাকলে রুটটা নেই, আর Rust বাইরের কাউকে এই পথে ঢুকতে দেয় না।
const crypto = require('crypto');

const PATH = '/__livo/bans';
const AFTER = '/__livo/after';
const ACCOUNT = '/__livo/account';
const digest = (v) => crypto.createHash('sha256').update(String(v || '')).digest();

/** নতুন ডিপোজিটের অনুরোধ: SMS এসে থাকলে অনুমোদন, নইলে অ্যাডমিনকে জানানো। @returns {Promise<boolean>} অনুমোদিত কি না */
async function depositMade(user, id) {
  const d = (await require('../db').pool.query("SELECT p.method, p.amount, u.username FROM payment_requests p JOIN users u ON u.id = p.user_id WHERE p.id = $1 AND p.user_id = $2 AND p.type = 'deposit'", [id, user])).rows[0];
  return !!d && (await require('../routes/payment').depositRequested({ id, method: d.method, amount: Number(d.amount), username: d.username })).approved;
}

/** Rust টাকার কাজ COMMIT করার পর Node-এর ভাগ। অঙ্ক সবসময় ডাটাবেসের সারি থেকে, অনুরোধ থেকে নয়। */
async function after(req, res) {
  const { kind } = req.query; const user = Number(req.query.user), id = Number(req.query.id);
  if (!Number.isSafeInteger(user) || !Number.isSafeInteger(id)) return res.status(400).end();
  const { pool } = require('../db');
  const one = async (sql) => (await pool.query(sql, [id, user])).rows[0];
  if (kind === 'notice') { // খোলা পাতায় সাথে সাথে দেখানো
    const row = await one('SELECT id, title, message, type, is_read, created_at FROM notifications WHERE id = $1 AND user_id = $2');
    if (!row) return res.status(404).end();
    const { emitToUser, emitBadgeUpdate } = require('../services/notify');
    emitToUser(user, row);
    await emitBadgeUpdate(user);
  } else if (kind === 'bet') {
    const b = await one('SELECT bet_type, stake, liability FROM bets WHERE id = $1 AND user_id = $2');
    if (!b) return res.status(404).end();
    require('../services/betEffects').sportsBetPlaced({ betId: id, userId: user, risk: b.bet_type === 'lay' ? b.liability : b.stake });
  } else if (kind === 'acca') {
    const a = await one('SELECT stake FROM accumulators WHERE id = $1 AND user_id = $2');
    if (!a) return res.status(404).end();
    require('../services/accumulator').runEffects({ accaId: id, userId: user, stake: Number(a.stake) });
  } else if (kind === 'deposit') {
    await depositMade(user, id);
  } else if (kind === 'withdraw') {
    const w = await one("SELECT p.method, p.amount, u.username FROM payment_requests p JOIN users u ON u.id = p.user_id WHERE p.id = $1 AND p.user_id = $2 AND p.type = 'withdraw'");
    if (!w) return res.status(404).end();
    await require('../services/withdrawPin').logPinEvent(user, 'verify_success', { ip: req.query.ip || null });
    await require('../routes/payment').withdrawRequested({ id, method: w.method, amount: Number(w.amount), userId: user, username: w.username });
  } else if (kind === 'limited') {
    require('../services/auditLog').logRateLimitExceeded({ ip: null, userId: user, path: id ? `/matches/${id}/bet` : '/accumulator/place', method: 'POST', limiterName: id ? 'match-bet' : 'acca-bet', userAgent: null });
  } else return res.status(400).end();
  return res.status(204).end();
}

const rawBody = (req) => new Promise((resolve, reject) => {
  const c = []; let n = 0;
  req.on('data', (d) => { n += d.length; if (n > 65536) { reject(new Error('body too large')); req.destroy(); } else c.push(d); });
  req.on('end', () => resolve(Buffer.concat(c).toString())); req.on('error', reject);
});

// ডাটাবেসের কাজ Rust-এ শেষ; এখানে শুধু সকেট, খাতা, ইমেইল, Telegram আর টিকেট বানানো
// অ্যাডমিন প্যানেলের কাজের পরে (server-rs/src/desk.rs): এই সার্ভারের ক্যাশ, সকেট, অডিট ও Telegram
const svc = (name) => require(`../services/${name}`);
const DESK = {
  cache: (key) => svc('cache').del(key),
  active: (user) => svc('cache').del(svc('cacheKeys').userActiveStatus(user)),
  async settings() { await svc('settings').invalidateSettingsCache(); await svc('settings').loadSettings(); },
  words() { const fresh = this.app.get('refreshTranslationsCache'); if (fresh) fresh(); },
  flags: () => svc('featureFlags').invalidateCache(),
  popup: () => svc('promoPopup').invalidate(),
  hosts: () => require('../utils/imageHosts').refresh(),
  role: (key) => svc('rbac').invalidateRoleCache(key),
  socket: (user) => svc('socket').invalidateSocketAuth(user),
  ticker: (what) => svc('socket').emitTickerUpdate(what),
  market: (match, id, status) => svc('socket').emitMarketStatusChange(match, id, status),
  runner: (match, id, runner, status) => svc('socket').emitRunnerStatusChange(match, id, runner, status),
  async match(id) { const cache = svc('cache'); await cache.del(svc('cacheKeys').matchDetail(id)); await cache.del(`match:marketview:${id}`); },
  async notice(id) {
    const { pool } = require('../db'); const row = (await pool.query('SELECT * FROM notifications WHERE id = $1', [id])).rows[0]; if (!row) return;
    svc('notify').emitToUser(row.user_id, row); svc('notify').emitBadgeUpdate(row.user_id);
  },
  async push(id) { const { pool } = require('../db'); const row = (await pool.query('SELECT * FROM notifications WHERE id = $1', [id])).rows[0]; if (row) svc('notify').emitToUser(row.user_id, row); },
  support: (user, status) => svc('socket').notifySupportStatus(user, status),
  bets: (user, why) => svc('notify').emitMyBetsChanged(user, why),
  broadcast: (what) => svc('notify').emitBroadcast(what),
  referral: (user, deposit) => svc('referralRewards').afterDepositCommit(user, deposit),
  async gone(sids) { for (const sid of sids) await svc('sessionStore').destroySessionById(sid); },
  async forget(users) { for (const id of users) await svc('agents').forgetUserStatus(id); },
  method(what) { svc('telegramNotifications').notifyPaymentMethodChange({ ...what, actor: this.admin, ip: this.ip }).catch(() => {}); },
  quiet(event) { return svc('auditLog').logEvent({ ...event, actorType: 'admin', actorId: this.admin.id, actorUsername: this.admin.username }); },
  audit(event) { return svc('auditLog').logEvent({ ...event, req: this.req, actorType: 'admin', actorId: this.admin.id, actorUsername: this.admin.username }); },
  /** সন্দেহজনক চেষ্টা গোনা; কয়েকবার হলে ঠিকানা ব্লক */
  strike: function (what) { return svc('securityShield').report({ ...this.req, originalUrl: what.path, path: what.path, method: 'POST' }, what); },
  /** কাজের আগেই পুরনো চ্যাটে জানানো, ৩ সেকেন্ডের বেশি অপেক্ষা নয় */
  warn(event) { return Promise.race([svc('telegramNotifications').notifySecurityEvent({ actor: this.admin, ip: this.ip, ...event }), new Promise((r) => { setTimeout(r, 3000); })]); },
  suspend: (name) => svc('autoSuspend').invalidate(name),
  telegram(moved) {
    svc('telegramConfig').invalidateCache();
    if (moved && process.env.NODE_ENV !== 'test') svc('telegramWebhookSetup').registerWebhook().then((r) => { if (!r.ok) console.warn('Telegram webhook রেজিস্টার হয়নি:', r.description); });
  },
  alert(event) { svc('telegramNotifications').notifySecurityEvent({ actor: this.admin, ip: this.ip, ...event }).catch(() => {}); }
};

const CHORES = {
  async admin(b, app) {
    const self = { app, admin: b.admin, ip: b.ip, req: { ip: b.ip, requestId: b.request, headers: {}, get: (n) => (String(n).toLowerCase() === 'user-agent' ? b.agent : undefined) } };
    // একটা না হলেও বাকিগুলো চলে; আবার পাঠালে খাতায় দুবার উঠত
    for (const [name, ...args] of b.jobs) { try { await DESK[name].apply(self, args); } catch (e) { console.error(`অ্যাডমিনের পরের কাজ ${name}:`, e.message); } }
  },
  async seen(b) { require('../services/socket').notifyUserSeen(b.user); }, // অ্যাডমিন চ্যাট খুলেছে (server-rs/src/panel.rs)
  async device(b) {
    for (const sid of b.gone) await require('../services/sessionStore').destroySessionById(sid);
    await require('../services/fraudDetection').logAdminAction(null, b.username || 'SYSTEM', 'DEVICE_SESSION_REVOKED', `ইউজার #${b.user} — ডিভাইস লগআউট করা হয়েছে: ${b.name}`, null);
  },
  async devices(b) {
    for (const sid of b.gone) await require('../services/sessionStore').destroySessionById(sid);
    await require('../services/fraudDetection').logAdminAction(null, b.username || 'SYSTEM', 'ALL_OTHER_SESSIONS_REVOKED', `ইউজার #${b.user} — ${b.gone.length}টি অন্য ডিভাইস থেকে লগআউট করা হয়েছে`, null);
  },
  async excluded(b) {
    const cache = require('../services/cache');
    await cache.del(require('../services/cacheKeys').userActiveStatus(b.user)).catch(() => {});
  },
  async verify(b) {
    const url = require('../utils/publicUrl').buildUrl({ protocol: 'http', get: () => b.host }, b.link);
    require('../services/email').sendQueuedEmail('verification', b.email, { verifyUrl: url }).catch((e) => console.error('resend-verification email error:', e.message));
    await require('../routes/auth').logSystemEvent(b.user, b.username, 'EMAIL_VERIFICATION_RESEND', b.line, b.ip);
  },
  // গেম খোলা ও গেমের ওয়ালেট (server-rs/src/news.rs)
  gamealert(b) {
    const key = { job_failed: `job:${b.details.job}`, bet_sync_failed: `bet_sync:${b.provider}` }[b.alert];
    require('../services/gameAlerts').alert(b.alert, b.provider || null, b.details, key ? { key } : undefined);
  },
  owner(b) { require('../services/telegramNotify').notifyTelegram(b.text).catch(() => {}); },
  limited(b) { require('../services/auditLog').logRateLimitExceeded({ ip: b.ip, userId: b.user, path: b.path, method: b.method, limiterName: b.limiter, userAgent: b.agent || null }); },
  async support(b) {
    const socket = require('../services/socket'); const telegram = require('../services/telegramNotifications');
    const chat = b.chat && { ...b.chat, createdAt: new Date(b.chat.createdAt) };
    if (chat) socket.emitUserSupportMessage(b.user, chat);
    if (b.status) socket.notifySupportStatus(b.user, b.status);
    if (b.alert) socket.emitAdminAlert('chat', { title: require('../utils/i18n').t(b.english ? 'en' : 'bn', 'admin_chat_live_request_title'), message: b.username || '' });
    if (b.report) telegram.notifySupportReport({ userId: b.user, username: b.username, messageId: chat.id, reportId: b.report, category: b.category, data: b.data });
    else if (b.live) telegram.notifySupportMessage({ userId: b.user, username: b.username, liveAgent: true, messageId: chat ? chat.id : null, topic: b.topic || null });
  },
  ticket: async (b) => require('../services/queue').enqueue('ticket_issue', { orderId: String(b.order) })
};

/** লগইন, রেজিস্ট্রেশন ও লগআউটে Node-এর ভাগ (server-rs/src/accounts.rs)। পাসওয়ার্ড কখনো এখানে আসে না। */
async function account(req, res) {
  const b = JSON.parse(await rawBody(req));
  const headers = { 'user-agent': b.ua || '', ...(b.fingerprint ? { 'x-device-fingerprint': b.fingerprint } : {}) };
  const visitor = { ip: b.ip || '', sessionID: b.sid, headers, get: (n) => headers[String(n).toLowerCase()], body: {} };
  // res.json নয়: ব্রাউজারে যাওয়া JSON-এর ঘর-ছাঁটাই (services/responseGuard.js) ভেতরের এই উত্তরে চলে না
  const answer = (v) => res.type('application/json').end(JSON.stringify(v));
  if (b.kind === 'report') return answer(await require('../services/dbContext').runAs('staff', () => require('./gatewayReports').reports(b.wanted)));
  if (b.kind === 'deposit') return answer({ approved: await depositMade(b.user, b.id) });
  if (b.kind === 'failed') {
    require('../services/fraudDetection').scanFailedLogin(b.identifier, b.user, b.ip, b.ua || '').catch((e) => console.error('scanFailedLogin error:', e.message));
  } else if (b.kind === 'login') {
    const d = await require('../services/deviceTracking').recordDeviceLogin(visitor, b.user, b.log);
    require('../services/fraudDetection').scanLogin(b.user, { ip: b.ip, isNewDevice: d && d.isNewDevice, location: d && d.location }).catch((e) => console.error('scanLogin error:', e.message));
    await require('../routes/auth').googleJoined(visitor, b.user, b.note || {}, d);
  } else if (b.kind === 'google') {
    await require('../routes/auth').googleJoined(visitor, b.user, b.note || {}, null);
  } else if (b.kind === 'registered') {
    const device = await require('../services/deviceTracking').recordDeviceLogin(visitor, b.user, b.log);
    await require('../routes/auth').finishRegistration(visitor, { id: b.user, username: b.username, email: b.email, phone: b.phone, device });
  } else if (b.kind === 'settled') { // বাজির ফল মেটানো হয়েছে (server-rs/src/settle.rs): খোলা পাতায় জানানো ও খাতায় লেখা
    const { pool } = require('../db');
    const { emitToUser, emitMyBetsChanged } = require('../services/notify');
    const { logAdminAction, logEvent } = require('../services/auditLog');
    if (b.sure) {
      for (const n of (await pool.query('SELECT * FROM notifications WHERE id = ANY($1::int[]) ORDER BY id', [b.notices])).rows) { emitToUser(n.user_id, n); emitMyBetsChanged(n.user_id, 'settled'); }
      const m = (await pool.query('SELECT match_id FROM markets WHERE id = $1', [b.market])).rows[0];
      if (m) await require('../services/cache').del(require('../services/cacheKeys').matchDetail(m.match_id)).catch(() => {});
    }
    await logAdminAction(b.admin, b.username, 'MARKET_SETTLED', `Market #${b.market} settled — winning_runner=${b.winner}, ${b.bets} bets, ${b.winners} winners${b.sure ? '' : ' (COMMIT-এর ফল জানা যায়নি, যাচাই করুন)'}`, b.ip);
    await logEvent({
      req: visitor, actorType: 'admin', actorId: b.admin, actorUsername: b.username, action: 'MARKET_SETTLED', category: 'financial', status: b.sure ? 'success' : 'failure', riskLevel: 'high',
      details: { marketId: String(b.market), winningRunner: b.winner, betsSettled: b.bets, winnersCount: b.winners }
    });
  } else if (b.kind === 'reviewed') { // অ্যাডমিন অনুমোদন বা বাতিল করেছে (server-rs/src/approve.rs): রেফারেল ও অডিট খাতা
    await require('../routes/payment').reviewed(visitor, b);
  } else if (b.kind === 'gateway') { // SSLCommerz-এর IPN-এ ডিপোজিট জমা হয়েছে (server-rs/src/gateway.rs): রেফারেল
    await require('../routes/payment').gatewayPaid(b.id);
    require('../services/integrationStatus').recordIntegrationResult('payment:sslcommerz', true, null);
  } else if (b.kind === 'edited' && CHORES[b.what]) { // সদস্যের ছোট কাজ (server-rs/src/chores.rs)
    await CHORES[b.what](b, req.app);
  } else if (b.kind === 'edited') { // সদস্য নিজের তথ্য বদলেছে (server-rs/src/edit.rs): জানানো, খাতা, অন্য ডিভাইস থেকে লগআউট
    const { notifySecurity } = require('../services/notify');
    if (b.what === 'card_added') await notifySecurity(b.user, 'card_added', { name: b.name, last: b.last });
    else if (b.what === 'password') {
      require('../services/cache').del(`auth:active:${b.user}`).catch(() => {});
      await require('../services/deviceTracking').revokeAllOtherSessions(b.user, b.sid, 'PASSWORD_CHANGE');
    } else {
      const { logPinEvent } = require('../services/withdrawPin');
      const [event, action, verb] = { pin_created: ['created', 'WITHDRAW_PIN_CREATED', 'created'], pin_changed: ['changed', 'WITHDRAW_PIN_CHANGED', 'changed'], pin_reset: ['reset', 'WITHDRAW_PIN_RESET', 'reset'] }[b.what];
      if (b.what === 'pin_changed') await logPinEvent(b.user, 'verify_success', { ip: b.ip });
      await logPinEvent(b.user, event, { ip: b.ip });
      await require('../services/auditLog').logAdminAction(b.user, b.username, action, `User #${b.user} ${verb} their Withdraw PIN`, b.ip);
      if (b.what === 'pin_reset') await notifySecurity(b.user, 'pin_reset');
    }
  } else if (b.kind === 'reset') { // নতুন পাসওয়ার্ড বসেছে (server-rs/src/recover.rs): পুরনো সেশন বাতিল, অডিট, মালিককে জানানো
    if (b.token) require('../services/cache').del(`reset_token:${b.token}`).catch(() => {});
    await require('../routes/auth').afterPasswordReset({ ...visitor, t: (key) => require('../utils/i18n').t(b.english ? 'en' : 'bn', key) }, { id: b.user, username: b.username }, b.via);
  } else if (b.kind === 'resetrefused') { // সরাসরি রিসেট হয়নি (accounts.rs forgot): শুধু খাতা, ইউজারকে জানানো হয় না
    require('../routes/auth').directResetRefused(visitor, { reason: b.reason, userId: b.user });
  } else if (b.kind === 'resetnote') { // রিসেট পাতা থেকে সাপোর্টে বার্তা (server-rs/src/recover.rs)
    await require('../routes/auth').supportNote({ ...visitor, t: (key) => require('../utils/i18n').t(b.english ? 'en' : 'bn', key) }, b.identifier, require('../services/passwordResetCodes').cleanNote(b.note), b.ip, b.ua || '');
  } else if (b.kind === 'walletpaid') { // bKash/Nagad/Rocket/Upay-এর কলব্যাকে ডিপোজিট জমা হয়েছে (server-rs/src/ewallet.rs)
    await require('../services/walletCallback').paidByRust(visitor, b);
  } else if (b.kind === 'smspaid' || b.kind === 'sms') { // পেমেন্ট ফোনের SMS (server-rs/src/sms.rs): জমা হওয়ার পরের কাজ, বা না-মেলা ডিপোজিটের সিদ্ধান্ত
    const match = require('../services/smsDeposit/match');
    await require('../services/dbContext').runAs('callback', () => (b.kind === 'sms' ? match.afterSms(b.linked, b.record) : match.paidByRust(b)));
  } else if (b.kind === 'logout') {
    require('../services/socket').disconnectSession(b.sid);
  } else return res.status(400).end();
  return answer({});
}

const fromGateway = (req, token = process.env.LIVO_GATEWAY_TOKEN) => !!token && crypto.timingSafeEqual(digest(req.headers['x-livo-gateway']), digest(token));
/** সামনের Rust সার্ভার এই ঠিকানা থেকে কতগুলো লগইন/রেজিস্ট্রেশন অনুরোধ দেখেছে; Rust না থাকলে ০ */
const seenByGateway = (req) => (req && req.headers && req.headers['x-livo-seen'] && fromGateway(req) ? Number(req.headers['x-livo-seen']) || 0 : 0);

function gatewayBans(token = process.env.LIVO_GATEWAY_TOKEN) {
  if (!token) return (req, res, next) => next();
  const expected = digest(token);
  return async (req, res, next) => {
    if (![PATH, AFTER, ACCOUNT].includes(req.path) || !crypto.timingSafeEqual(digest(req.headers['x-livo-gateway']), expected)) return next();
    try {
      if (req.path === AFTER) return await after(req, res);
      if (req.path === ACCOUNT) return req.method === 'POST' ? await account(req, res) : res.status(405).end();
      const ips = await require('../services/securityShield').blockedIps();
      return res.type('text/plain').send(ips.join('\n'));
    } catch (e) {
      console.error('gateway bans error:', e.message);
      return res.status(503).end();
    }
  };
}

module.exports = { gatewayBans, seenByGateway };
