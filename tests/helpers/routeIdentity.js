// রুট-সুইপ টেস্টের পরিচয়: একটা আসল লগইন সেশনের ছবি। ভুল রুটে গেলে সেশন মুছে যায়, তাই প্রতি অনুরোধের আগে
// ছবিটা ফেরানো হয়। helpers/routeInventory.js আগে require করতে হবে।
const request = require('supertest');
const { pool } = require('../../db');
const { app, getCsrfAgent, extractCsrfToken, uniqueUsername, uniquePhone, REALISTIC_UA, fakeIp } = require('./app');
const { passAgent2FA } = require('./admin2fa');
const { getActiveSessionStore } = require('../../services/sessionStore');
const agentsSvc = require('../../services/agents');

const sess = (op, ...a) => new Promise((ok, no) => getActiveSessionStore()[op](...a, (e, v) => (e ? no(e) : ok(v))));
const sidOf = (cookie) => decodeURIComponent(/=([^;]+)/.exec(cookie)[1]).replace(/^s:/, '').split('.')[0];

async function capture(agent, extra = {}) {
  const res = await agent.get('/csrf-token');
  const cookie = (res.headers['set-cookie'] || []).map((c) => c.split(';')[0]).find((c) => /=s(%3A|:)/.test(c));
  const sid = sidOf(cookie);
  return { ...extra, cookie, sid, data: await sess('get', sid), token: res.body.token };
}

// অ্যাপ সেশন মোছা শেষ হওয়ার আগেই উত্তর দেয়; সেই মোছা যেন পরের অনুরোধের সেশন না মোছে, তাই আগে শেষ হতে দেওয়া হয়
const deleting = new Map(); // sid → চলমান মোছা
const store = getActiveSessionStore();
const destroy = store.destroy;
store.destroy = function (sid, fn) {
  const done = new Promise((ok) => destroy.call(this, sid, (...a) => { ok(); if (fn) fn(...a); }));
  deleting.set(sid, Promise.all([deleting.get(sid), done]));
};

/** r = routeInventory-র রুট; vars = পাথের :নাম → মান। */
async function hit(who, r, { vars = {}, body, query, headers = {} } = {}) {
  await deleting.get(who.sid);
  await sess('set', who.sid, who.data);
  const url = r.path.replace(/\{[^}]*\}/g, '').replace(/:(\w+)/g, (_, n) => encodeURIComponent(vars[n] === undefined ? (vars['*'] || '1') : vars[n]));
  let req = request(app)[r.method.toLowerCase()](url).query(query || {}).set('Cookie', who.cookie)
    .set('X-Forwarded-For', fakeIp()).set('User-Agent', REALISTIC_UA).set(headers);
  if (r.method !== 'GET') req = req.set('X-CSRF-Token', who.token || '').type('form').send(body || { amount: 1 });
  return req;
}

async function register(prefix) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername(prefix);
  const phone = uniquePhone();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone, password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const { id } = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0];
  return { agent, id, username, phone };
}

async function makeAgent() {
  const username = uniqueUsername('ra').slice(0, 14);
  const a = await agentsSvc.createAgent({ username, password: 'AgentPass#2026x' });
  const b = request.agent(app);
  const page = await b.get(`/ag/${a.link_code}`).set('User-Agent', REALISTIC_UA);
  await b.post(`/ag/${a.link_code}/login`).set('User-Agent', REALISTIC_UA).type('form')
    .send({ _csrf: extractCsrfToken(page.text), username, password: 'AgentPass#2026x' });
  await passAgent2FA(b, a.link_code);
  return capture(b, { code: a.link_code, agentId: a.id });
}

module.exports = { capture, hit, register, makeAgent };
