// tests/parity/fakeHouses.js
// চার গেম-প্রোভাইডারের নকল সার্ভার (পোর্ট 4292): সই যাচাই করে, প্রতি খেলোয়াড়ের ব্যালেন্স রাখে, আর কে কী চেয়েছে লিখে রাখে (launch.js)।
const http = require('http');
const signer = require('../../services/dbGaming/signer');
const { readConfig } = require('../../services/dbGaming/config');
const slots = require('../../services/dbGaming/slotsApi');
const live = require('../../services/liveCasinoService');

const log = []; // { house, op, who, params, sign }
const players = new Map(); // "house|login" -> { money, orders: Map, plan: {op: [উত্তর...]}, password }
const player = (house, login) => { const k = `${house}|${login}`; if (!players.has(k)) players.set(k, { money: 0, orders: new Map(), plan: {}, known: false, password: null }); return players.get(k); };
/** পরের কয়েকটা উত্তর ঠিক করে দেওয়া: ফাংশন বা { status, body } */
const plan = (house, login, op, list) => { player(house, login).plan[op] = [...list]; };

/** তালিকার কল: নাম → (params) => উত্তর; পরীক্ষা বসায় (syncJobs.js) */
const feed = {};
const HOUSES = {
  scorpio(req, path, body) {
    const p = body ? JSON.parse(body) : {}; const op = path.replace('/v1/', ''); if (req.method === 'GET') return { op, params: {}, sign: req.headers.authorization === `Bearer ${process.env.SCORPIO_API_TOKEN}`, answer: () => ({ success: true, data: feed[`scorpio/${op}`] }) }; const who = p.playerExternalId;
    return { op, who, params: p, sign: req.headers.authorization === `Bearer ${process.env.SCORPIO_API_TOKEN}`, answer: () => ({ success: true, message: 'ok', data: op === 'game/launch' ? { gameUrl: `https://play.scorpio.test/g?t=${p.gameCode}&l=${p.language}` } : {} }), refuse: (m) => ({ success: false, message: m }) };
  },
  slots(req, path, body, query) {
    const c = readConfig('db-slots'); const p = body ? JSON.parse(slots.decrypt(body, c.secretKey, c.aesIv)) : {}; const sign = slots.verifySign(query.get('agent'), query.get('timestamp'), c.secretKey, query.get('sign')) && /^\d{10}$/.test(query.get('randno')) && Math.abs(Date.now() / 1000 - Number(query.get('timestamp'))) < 5;
    if (['/gameConfig', '/queryGameOrders'].includes(path)) return { op: path.slice(1), params: p, sign, answer: () => ({ code: 1000, msg: 'ok', data: (feed[`slots${path}`] || (() => []))(p) }) };
    return { op: path.slice(1), who: p.memberId, params: p, sign, answer: () => ({ code: 1000, msg: 'ok', data: `https://play.slots.test/${p.gameId || 'lobby'}` }), refuse: (m) => ({ code: 2001, msg: m }) };
  },
  esports(req, path, body, query) {
    const c = readConfig('db-esports'); const all = Object.fromEntries(query); const { sign, ...p } = all;
    if (path.includes('/pull/')) { const hex = require('../../services/dbGaming/esportsPull').pullMd5(p, c.secretKey); const got = sign.slice(2, 11) + sign.slice(13, 21) + sign.slice(23, 38); return { op: path, params: p, sign: sign.length === 40 && got === hex, answer: () => feed[`esports${path}`](p) }; }
    const op = { '/api/member/register': 'register', '/api/v2/member/login': 'login', '/api/fund/getBalance': 'balance', '/api/fund/transfer': p.type === '1' ? 'deposit' : 'withdraw', '/api/fund/transferQuery': 'query' }[path];
    const w = player('esports', p.username); const no = p.merOrderId; const orders = player('esports', 'orders').orders;
    return {
      op, who: p.username, order: no, params: p, sign: signer.sign(p, c, op) === sign, refuse: (m) => ({ status: 'false', data: m }),
      answer: () => {
        if (op === 'register') { if (w.known) return { status: 'false', data: 'the username is already registered' }; w.known = true; w.password = p.password; return { status: 'true', data: 'ok' }; }
        if (op === 'login') { if (!w.known) return { status: 'false', data: 'username not exist' }; return { status: 'true', data: { pc: `https://pc.esports.test/${p.lang}`, h5: `https://h5.esports.test/${p.lang}` } }; }
        if (op === 'balance') return { status: 'true', data: String(w.money.toFixed(2)) };
        if (op === 'query') return orders.has(no) ? { status: 'true', data: { merOrderId: no, status: orders.get(no) } } : { status: 'false', data: 'merOrderId not found' };
        w.money += (op === 'deposit' ? 1 : -1) * Number(p.amount); orders.set(no, '3'); return { status: 'true', data: 'ok' };
      }
    };
  },
  panda(req, path, body) {
    const c = readConfig('panda-sports'); const { signature, ...p } = Object.fromEntries(new URLSearchParams(body)); const op = { '/api/user/create': 'register', '/api/user/login': 'login', '/api/fund/balance': 'balance', '/api/fund/deposit': 'deposit', '/api/fund/withdraw': 'withdraw', '/api/fund/getTransferRecord': 'transferQuery', '/api/bet/queryBetListV2': 'betRecords', '/api/user/checkUserOnline': 'probe' }[path];
    if (op === 'betRecords') return { op, params: p, sign: signer.sign(p, c, op) === signature, answer: () => ({ status: true, code: '0000', data: feed['panda/bets'](p) }) };
    const w = player('panda', p.userName); const orders = player('panda', 'orders').orders;
    return {
      op, who: p.userName, order: p.transferId, params: p, sign: signer.sign(p, c, op) === signature, refuse: (m) => ({ status: false, code: '9999', msg: m }),
      answer: () => {
        const ok = (data) => ({ status: true, code: '0000', msg: 'ok', data });
        if (op === 'register') { const was = w.known; w.known = true; return was ? { status: false, code: '2003', msg: 'exists' } : ok(null); }
        if (op === 'login') return ok({ domain: 'x', loginUrl: `https://play.panda.test/?token=t&lang=${p.language}&terminal=${p.terminal}` });
        if (op === 'balance') return ok({ balance: w.money });
        if (op === 'transferQuery') return orders.has(p.transferId) ? ok([{ transferId: p.transferId, status: orders.get(p.transferId) }]) : { status: false, code: '3001', msg: 'none' };
        w.money += (op === 'deposit' ? 1 : -1) * Number(p.amount); orders.set(p.transferId, 'success'); return ok(null);
      }
    };
  },
  live(req, path, body) {
    const c = live.getConfig(); const b = JSON.parse(body); const text = live.aesDecrypt(b.params, c.aesKey, c); const p = JSON.parse(text); if (path.startsWith('/data/')) return { op: path.split('/')[3], params: p, sign: live.md5Sign(text, c.md5Key) === b.signature && req.headers.merchantcode === c.merchantCode && req.headers.pageindex === String(p.pageIndex), answer: () => ({ code: '200', message: 'Success', data: feed['live/bets'](p) }) }; const op = path.split('/')[3]; const w = player('live', p.loginName);
    return {
      op, who: p.loginName, order: p.transferNo, params: { ...p, version: path.split('/')[4] }, sign: live.md5Sign(text, c.md5Key) === b.signature && b.merchantCode === c.merchantCode, refuse: (m, code = '90000') => ({ code, message: m }),
      answer: () => {
        const ok = (data) => ({ code: '200', message: 'Success', data }); const no = (code) => ({ code, message: 'refused' });
        if (op === 'create') { if (w.known) return no('20000'); w.known = true; w.password = p.loginPassword; return ok({ create: 'success' }); }
        if (op === 'resetLoginPwd') { w.password = p.newPassword; return ok({ resetLoginPwd: 'success' }); }
        if (op === 'checkMaintaince') return ok({ maintaince: 0 });
        if (op === 'tryPlay') return ok({ URL: 'https://try.live.test/' });
        if (op === 'forwardGame') return !w.known ? no('20001') : w.password !== p.loginPassword ? no('20009') : ok({ URL: `https://play.live.test/${p.gameTypeId || p.tableId || 'lobby'}?d=${p.deviceType}` });
        if (op === 'balance') return ok({ balance: w.money.toFixed(6) });
        if (op === 'transfer') return w.orders.has(p.transferNo) ? ok({ tradeNo: p.transferNo, amount: 1, transferStatus: w.orders.get(p.transferNo) }) : no('30007');
        if (op === 'fastGame') { w.known = true; w.password = p.loginPassword; if (p.amount) { w.money += p.amount; w.orders.set(p.transferNo, 0); } return ok({ create: 'success', deposit: p.amount ? 'success' : undefined, url: 'https://fast.live.test/' }); }
        w.money += (op === 'deposit' ? 1 : -1) * p.amount; w.orders.set(p.transferNo, 0); return ok({ [op]: `${op} done`, balance: w.money });
      }
    };
  }
};

function start(port = 4292) {
  const server = http.createServer((req, res) => {
    const c = []; req.on('data', (d) => c.push(d)); req.on('end', async () => {
      const url = new URL(req.url, 'http://x'); const [, house, ...rest] = url.pathname.split('/'); let out;
      try { out = HOUSES[house](req, `/${rest.join('/')}`, Buffer.concat(c).toString(), url.searchParams); } catch (e) { console.error('নকল প্রোভাইডার:', house, url.pathname, e.message); res.statusCode = 500; return res.end(); }
      log.push({ house, op: out.op, who: out.who, order: out.order, params: out.params, sign: out.sign, kind: req.headers['content-type'] || null, method: req.method });
      const next = (player(house, out.who).plan[out.op] || []).shift(); let status = 200; let answer;
      if (typeof next === 'function') ({ status = 200, body: answer } = await next(out)); else answer = next === undefined ? out.answer() : next;
      if (status === 0) return req.socket.destroy();
      res.statusCode = status; res.setHeader('content-type', 'application/json'); res.end(typeof answer === 'string' ? answer : JSON.stringify(answer));
    });
  });
  return new Promise((resolve) => { server.listen(port, '127.0.0.1', () => resolve(server)); });
}
module.exports = { feed, start, log, player, plan };
