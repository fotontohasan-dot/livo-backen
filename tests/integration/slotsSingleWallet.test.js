// DB Slots (DB多寳电子) Single Wallet over real HTTP + Postgres.
// Platform side re-implemented from the doc: URL agent/timestamp/randno/sign
// (MD5(agent+timestamp+key) + 2 random chars at 0 / after 9 / after 17 / end), body
// Base64(AES-CBC-PKCS5(JSON, key, iv)) as text/plain; money in cents.
const crypto = require('crypto');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const AGENT = 'j1ualxpr249qby3l1x';
const KEY = 'A678Cb51413gyi66';
const IV = '0102030405060708';
const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const enc = (obj, key = KEY) => {
  const c = crypto.createCipheriv('aes-128-cbc', Buffer.from(key), Buffer.from(IV));
  return Buffer.concat([c.update(JSON.stringify(obj), 'utf8'), c.final()]).toString('base64');
};
const signOf = (ts, key = KEY) => { const h = md5(`${AGENT}${ts}${key}`); return `Sh${h.slice(0, 9)}yA${h.slice(9, 17)}QH${h.slice(17)}p3`; };

let pool;
const created = [];
let seq = 0;
const tid = () => `${Date.now()}${String(++seq).padStart(4, '0')}`;

const dec = (b64, key = KEY) => {
  const d = crypto.createDecipheriv('aes-128-cbc', Buffer.from(key), Buffer.from(IV));
  return JSON.parse(Buffer.concat([d.update(Buffer.from(b64, 'base64')), d.final()]).toString('utf8'));
};

function rawPost(action, body, { key = KEY, agent = AGENT } = {}) {
  const ts = Math.floor(Date.now() / 1000);
  const qs = new URLSearchParams({ agent, timestamp: String(ts), randno: '2544697854', sign: signOf(ts, key) });
  return helpers.freshRequest().post(`/wallet-callback/db-slots/${action}?${qs}`).set('Content-Type', 'text/plain').send(enc(body, key));
}
// The answer comes back AES-encrypted like the request (platform requirement); decrypt it as the platform would.
async function post(action, body, o) {
  const res = await rawPost(action, body, o);
  expect(res.status).toBe(200);
  expect(res.headers['content-type']).toMatch(/^text\/plain/);
  return { status: res.status, text: res.text, body: dec(res.text) };
}
const change = (memberId, o) => post('balanceChange', {
  memberId, betId: o.betId || `B${tid()}`, tradeId: o.tradeId || tid(), refTradeId: o.ref || '', tradeType: o.type,
  currency: 'BDT', tradeAmount: o.cents, gameId: 1745
}, o);

async function makePlayer(coins = 500) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',$3) RETURNING id`,
    ['sl_' + Date.now() + Math.random().toString(36).slice(2, 6), '4' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  const id = r.rows[0].id;
  created.push(id);
  const memberId = `slt${String(id).padStart(8, '0')}`;
  await pool.query(`INSERT INTO dbg_accounts (provider, user_id, login_name, provider_created) VALUES ('db-slots', $1, $2, true)`, [id, memberId]);
  return { id, memberId };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);

beforeAll(async () => {
  Object.assign(process.env, {
    DB_SLOTS_API_URL: 'https://openapi.example.test', DB_SLOTS_DATA_URL: 'https://betinfo.example.test',
    DB_SLOTS_MERCHANT_CODE: AGENT, DB_SLOTS_SECRET_KEY: KEY, DB_SLOTS_AES_IV: IV
  });
  ({ pool } = require('../../db'));
});

afterAll(async () => {
  for (const id of created) {
    for (const sql of ['DELETE FROM provider_transactions WHERE user_id = $1', 'DELETE FROM dbg_bet_records WHERE user_id = $1',
      'DELETE FROM dbg_accounts WHERE user_id = $1', 'DELETE FROM coin_transactions WHERE user_id = $1', 'DELETE FROM users WHERE id = $1']) {
      await pool.query(sql, [id]).catch(() => {});
    }
  }
});

describe('envelope (doc §3.2)', () => {
  const api = require('../../services/dbGaming/slotsApi');
  test('sign: interference characters at 0 / after 9 / after 17 / end, 40 chars; verify strips them', () => {
    const s = api.makeSign(AGENT, 1577445928, KEY, (() => { const f = ['Sh', 'yA', 'QH', 'p3']; let i = 0; return () => f[i++]; })());
    expect(s).toBe(signOf(1577445928));
    expect(s).toHaveLength(40);
    expect(api.verifySign(AGENT, 1577445928, KEY, s)).toBe(true);
    expect(api.verifySign(AGENT, 1577445929, KEY, s)).toBe(false);
  });
  test('AES-CBC/PKCS5 round trip with the platform IV', () => {
    const b = api.encrypt({ memberId: 'zhangsan001' }, KEY, IV);
    expect(b).toBe(enc({ memberId: 'zhangsan001' }));
    expect(JSON.parse(api.decrypt(b, KEY, IV))).toEqual({ memberId: 'zhangsan001' });
  });
});

describe('queryBalance', () => {
  test('balance in cents', async () => {
    const p = await makePlayer(98.5);
    expect((await post('queryBalance', { memberId: p.memberId })).body).toEqual({ code: 1000, msg: '操作成功', data: { balance: 9850 } });
  });
  test('unknown player → 10101; wrong key → 10102', async () => {
    expect((await post('queryBalance', { memberId: 'nobody' })).body.code).toBe(10101);
    const p = await makePlayer();
    expect((await post('queryBalance', { memberId: p.memberId }, { key: 'B678Cb51413gyi66' })).body.code).toBe(10102);
  });
});

describe('balanceChange', () => {
  test('bet −, payout +, activity +; data in cents', async () => {
    const p = await makePlayer(100);
    const bet = await change(p.memberId, { type: 1, cents: 2000 });
    expect(bet.body).toEqual({ code: 1000, msg: '操作成功', data: { tradeType: 1, tradeAmount: 2000, balance: 8000 } });
    await change(p.memberId, { type: 2, cents: 5050 });
    await change(p.memberId, { type: 4, cents: 100 });
    expect(await coins(p.id)).toBe(131.5);
  });

  test('payout of 0 is accepted and changes nothing', async () => {
    const p = await makePlayer(10);
    expect((await change(p.memberId, { type: 2, cents: 0 })).body.code).toBe(1000);
    expect(await coins(p.id)).toBe(10);
  });

  test('not enough money → 10002, nothing moves', async () => {
    const p = await makePlayer(10);
    expect((await change(p.memberId, { type: 1, cents: 1001 })).body.code).toBe(10002);
    expect(await coins(p.id)).toBe(10);
  });

  test('a repeated tradeId moves money once and answers with the CURRENT balance', async () => {
    const p = await makePlayer(100);
    const tradeId = tid();
    const [a, b] = await Promise.all([change(p.memberId, { type: 1, cents: 1000, tradeId }), change(p.memberId, { type: 1, cents: 1000, tradeId })]);
    expect([a.body.code, b.body.code]).toEqual([1000, 1000]);
    await change(p.memberId, { type: 2, cents: 500 });
    const again = await change(p.memberId, { type: 1, cents: 1000, tradeId });
    expect(again.body).toMatchObject({ code: 1000, data: { balance: 9500 } });
    expect(await coins(p.id)).toBe(95);
  });

  test('cancel (3) refunds the referenced bet once; cancel of an unknown trade → 1000 and that trade is refused later', async () => {
    const p = await makePlayer(100);
    const betTrade = tid();
    await change(p.memberId, { type: 1, cents: 3000, tradeId: betTrade });
    expect(await coins(p.id)).toBe(70);
    expect((await change(p.memberId, { type: 3, cents: 3000, ref: betTrade })).body.code).toBe(1000);
    expect((await change(p.memberId, { type: 3, cents: 3000, ref: betTrade })).body.code).toBe(1000);
    expect(await coins(p.id)).toBe(100);

    const ghost = tid();
    expect((await change(p.memberId, { type: 3, cents: 500, ref: ghost })).body.code).toBe(1000);
    expect((await change(p.memberId, { type: 1, cents: 500, tradeId: ghost })).body.code).toBe(10004);
    expect(await coins(p.id)).toBe(100);
  });

  test('wrong key → 10003; wrong agent → 10003; banned player cannot bet but gets a payout', async () => {
    const p = await makePlayer(100);
    expect((await change(p.memberId, { type: 1, cents: 100, key: 'B678Cb51413gyi66' })).body.code).toBe(10003);
    expect((await change(p.memberId, { type: 1, cents: 100, agent: 'other' })).body.code).toBe(10003);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await change(p.memberId, { type: 1, cents: 100 })).body.code).toBe(10001);
    expect((await change(p.memberId, { type: 2, cents: 100 })).body.code).toBe(1000);
    expect(await coins(p.id)).toBe(101);
  });
});

describe('queryOrderStatus', () => {
  test('found → status 1 with amount in cents; not found → 10201', async () => {
    const p = await makePlayer(100);
    const tradeId = tid();
    await change(p.memberId, { type: 1, cents: 800, tradeId });
    expect((await post('queryOrderStatus', { tradeId, tradeType: 1 })).body)
      .toEqual({ code: 1000, msg: '操作成功', data: { status: 1, memberId: p.memberId, tradeAmount: 800, tradeId, tradeType: 1 } });
    expect((await post('queryOrderStatus', { tradeId: tid(), tradeType: 1 })).body.code).toBe(10201);
  });
});

describe('URL registered under the wrong interface', () => {
  test('a balance poll posted to /queryOrderStatus is answered as queryBalance', async () => {
    const p = await makePlayer(98.5);
    expect((await post('queryOrderStatus', { memberId: p.memberId })).body).toEqual({ code: 1000, msg: '操作成功', data: { balance: 9850 } });
  });
  test('a real order-status query on /queryOrderStatus is unchanged', async () => {
    expect((await post('queryOrderStatus', { tradeId: tid(), tradeType: 1 })).body.code).toBe(10201);
  });
});

describe('our calls', () => {
  const api = require('../../services/dbGaming/slotsApi');
  const { readConfig } = require('../../services/dbGaming/config');
  const cfg = () => readConfig('db-slots');

  test('launch one game: /launchGameById, signed URL, encrypted body with MD5 password and deviceType', async () => {
    let seen;
    const fetchImpl = async (url, opts) => { seen = { url, opts }; return { ok: true, status: 200, text: async () => '{"code":1000,"msg":"ok","data":"https://game.example/play?token=x"}' }; };
    const url = await api.launch(cfg(), { memberId: 'livo00000007', password: 'Pw123456', ip: '::ffff:1.2.3.4', gameId: '1745', isMobile: true, userAgent: 'Mozilla (iPhone)' }, { fetchImpl });
    expect(url).toBe('https://game.example/play?token=x');
    const u = new URL(seen.url);
    expect(u.pathname).toBe('/launchGameById');
    expect(api.verifySign(u.searchParams.get('agent'), u.searchParams.get('timestamp'), KEY, u.searchParams.get('sign'))).toBe(true);
    expect(u.searchParams.get('randno')).toMatch(/^\d{10}$/);
    expect(seen.opts.headers['Content-Type']).toBe('text/plain');
    expect(JSON.parse(api.decrypt(seen.opts.body, KEY, IV))).toEqual({
      memberId: 'livo00000007', memberName: 'livo00000007', memberPwd: md5('Pw123456'), deviceType: 2, memberIp: '1.2.3.4', gameId: 1745
    });
  });

  test('lobby → /launchGame without gameId; error code surfaces', async () => {
    const fetchImpl = async (url) => ({ ok: true, status: 200, text: async () => (url.includes('/launchGame?') ? '{"code":2008,"msg":"商户编号错误"}' : '{}') });
    await expect(api.launch(cfg(), { memberId: 'a', password: 'b', gameId: 'lobby' }, { fetchImpl })).rejects.toMatchObject({ code: '2008' });
  });

  test('gameConfig → games list', async () => {
    const fetchImpl = async () => ({ ok: true, status: 200, text: async () => '{"code":1000,"msg":"ok","data":{"games":[{"gameId":1812,"gameName":"一万零一夜","status":1,"iconUrl":"https://x/1812.png"}],"types":[]}}' });
    const r = await api.gameConfig(cfg(), { fetchImpl });
    expect(r.games[0]).toMatchObject({ gameId: 1812, status: 1 });
  });

  test('bet sync: queryGameOrders on the Bet Info host, cents → BDT, ids exact, window ≤ 30 min', async () => {
    const p = await makePlayer(0);
    await pool.query("DELETE FROM dbg_sync_state WHERE provider = 'db-slots'");
    let seen;
    const fetchImpl = async (url, opts) => {
      seen = { url, body: JSON.parse(api.decrypt(opts.body, KEY, IV)) };
      return { ok: true, status: 200, text: async () => `{"code":1000,"msg":"ok","data":{"list":[{"bi":6870420769806483519,"mi":10000,"mmi":"${p.memberId}","st":1599643365,"et":1599644490,"gi":1745,"gn":"大闹天宫","mw":-4999,"bc":5326,"tb":5326,"cur":"BDT","brt":"1"}],"pageNum":1,"pageSize":1000,"total":1}}` };
    };
    const w = require('../../workers/dbGamingSync');
    const out = await w.syncSlots(cfg(), { fetchImpl, pageDelayMs: 0 });
    expect(out.error).toBeUndefined();
    expect(new URL(seen.url).origin).toBe('https://betinfo.example.test');
    expect(new URL(seen.url).pathname).toBe('/queryGameOrders');
    expect(seen.body.endTime - seen.body.beginTime).toBeLessThanOrEqual(1800);
    const row = (await pool.query("SELECT bet_id, user_id, bet_amount, valid_bet_amount, net_amount, payout_amount, is_settled FROM dbg_bet_records WHERE provider = 'db-slots' AND login_name = $1", [p.memberId])).rows[0];
    expect(row).toMatchObject({ bet_id: '6870420769806483519', user_id: p.id, is_settled: true });
    expect([Number(row.bet_amount), Number(row.valid_bet_amount), Number(row.net_amount), Number(row.payout_amount)]).toEqual([53.26, 53.26, -49.99, 3.27]);
  });

  test('bet sync: বেইজিং মধ্যরাতের সীমায় আটকে থাকে না (cursor মধ্যরাতের ১ সেকেন্ড আগে থাকলেও পরের দিনে এগোয়)', async () => {
    // আসল সাইটে cursor 2026-12-15T15:59:59Z-এ (বেইজিং মধ্যরাত − ১s) দুদিন আটকে ছিল: overlap বাদ দিয়ে শুরু
    // মধ্যরাতের আগে পড়ত, শেষ আবার মধ্যরাত − ১s — একই জানালা বারবার, "0 records"।
    const BJ = 8 * 3600 * 1000;
    const dayMs = 86400000;
    const lastMidnight = Math.floor((Date.now() + BJ) / dayMs) * dayMs - BJ;   // আজকের বেইজিং মধ্যরাত (UTC)
    const stuck = new Date(lastMidnight - dayMs - 1000);                         // গতকালের সীমা − ১s
    await pool.query(
      `INSERT INTO dbg_sync_state (provider, cursor_time, last_status) VALUES ('db-slots', $1, 'ok')
       ON CONFLICT (provider) DO UPDATE SET cursor_time = EXCLUDED.cursor_time`, [stuck]);
    const bodies = [];
    const fetchImpl = async (url, opts) => {
      bodies.push(JSON.parse(api.decrypt(opts.body, KEY, IV)));
      return { ok: true, status: 200, text: async () => '{"code":1000,"msg":"ok","data":{"list":[],"pageNum":1,"pageSize":1000,"total":0}}' };
    };
    const w = require('../../workers/dbGamingSync');
    const out = await w.syncSlots(cfg(), { fetchImpl, pageDelayMs: 0 });
    expect(out.error).toBeUndefined();
    const after = (await pool.query("SELECT cursor_time FROM dbg_sync_state WHERE provider = 'db-slots'")).rows[0].cursor_time;
    expect(new Date(after).getTime()).toBeGreaterThan(stuck.getTime());           // এগিয়েছে
    expect(bodies[0].beginTime * 1000).toBeGreaterThanOrEqual(lastMidnight - dayMs); // নতুন দিনের শুরু থেকে
    expect(bodies[0].endTime - bodies[0].beginTime).toBeLessThanOrEqual(1800);
  });
});

describe('callback answer format', () => {
  afterEach(() => { delete process.env.DB_SLOTS_CALLBACK_RESPONSE; });
  test('default: encrypted with the platform key + IV, not readable as JSON', async () => {
    const p = await makePlayer(10);
    const res = await rawPost('queryBalance', { memberId: p.memberId });
    expect(() => JSON.parse(res.text)).toThrow();
    expect(dec(res.text)).toEqual({ code: 1000, msg: '操作成功', data: { balance: 1000 } });
  });
  test('errors are encrypted too', async () => {
    const res = await rawPost('queryBalance', { memberId: 'nobody' });
    expect(dec(res.text).code).toBe(10101);
  });
  test('DB_SLOTS_CALLBACK_RESPONSE=plain → plain JSON', async () => {
    process.env.DB_SLOTS_CALLBACK_RESPONSE = 'plain';
    const p = await makePlayer(10);
    const res = await rawPost('queryBalance', { memberId: p.memberId });
    expect(res.headers['content-type']).toMatch(/json/);
    expect(res.body).toEqual({ code: 1000, msg: '操作成功', data: { balance: 1000 } });
  });
});

test('outbound call accepts an AES-encrypted platform reply', async () => {
  const api = require('../../services/dbGaming/slotsApi');
  const { readConfig } = require('../../services/dbGaming/config');
  const fetchImpl = async () => ({ ok: true, status: 200, text: async () => enc({ code: 1000, msg: 'ok', data: { url: 'https://g.example.test/x' } }) });
  await expect(api.call(readConfig('db-slots'), '/launchGame', { memberId: 'a' }, { fetchImpl })).resolves.toEqual({ url: 'https://g.example.test/x' });
});

test('caller outside the DB Slots IP list → 403', async () => {
  const res = await helpers.freshRequest().post('/wallet-callback/db-slots/queryBalance').set('X-Forwarded-For', '16.163.151.167').send('');
  expect(res.status).toBe(403);
});
