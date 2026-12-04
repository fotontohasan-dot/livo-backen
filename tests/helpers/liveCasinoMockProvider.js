// tests/helpers/liveCasinoMockProvider.js
// In-process fake of the Live Client Dock API. It really decrypts `params`
// (AES-ECB/PKCS5) and verifies `signature` (uppercase MD5 of json + md5Key),
// so the tests prove the wire format, not just our own round-trip.
//
// Per-call behaviour overrides:  mock.plan(method, [behaviour, …])  consumed in order
//   { code: '98888' }                     reject without executing
//   { executeThenCode: '98888' }          execute the money movement, then answer 98888
//   { hangMs: 500 }                       execute, then answer after hangMs (use with a short client timeout)
//   { hangMs: 500, execute: false }       never execute, answer late
//   { data: {...} }                       custom success data
const http = require('http');
const crypto = require('crypto');

function createMockProvider({ aesKey, md5Key, merchantCode }) {
  const state = {
    accounts: new Map(),       // loginName -> { password, balance, betEnabled }
    transfers: new Map(),      // transferNo -> { loginName, amount, direction, status }
    calls: [],                 // { method, params, headers }
    plans: new Map(),
    betRecords: []
  };

  const decrypt = (b64) => {
    const k = Buffer.from(aesKey, 'utf8');
    const d = crypto.createDecipheriv(`aes-${k.length * 8}-ecb`, k, null);
    return Buffer.concat([d.update(Buffer.from(b64, 'base64')), d.final()]).toString('utf8');
  };
  const md5 = (s) => crypto.createHash('md5').update(s + md5Key, 'utf8').digest('hex').toUpperCase();

  function nextPlan(method) {
    const q = state.plans.get(method);
    return q && q.length ? q.shift() : null;
  }

  function moveMoney(method, p) {
    const acc = state.accounts.get(p.loginName);
    if (!acc) return { code: '20001' };
    if (state.transfers.has(p.transferNo)) return { code: '30006' };
    if (method === 'withdraw' && acc.balance < p.amount) return { code: '30001' };
    acc.balance = Math.round((acc.balance + (method === 'deposit' ? p.amount : -p.amount)) * 100) / 100;
    state.transfers.set(p.transferNo, { loginName: p.loginName, amount: p.amount, direction: method, transferStatus: 0 });
    // docs §4.4/§4.5 response data
    return { code: '200', data: { [method]: `${method} done`, balance: acc.balance } };
  }

  function handle(method, p) {
    switch (method) {
      case 'create':
        if (state.accounts.has(p.loginName)) return { code: '20000' };
        state.accounts.set(p.loginName, { password: p.loginPassword, balance: 0, betEnabled: true });
        return { code: '200', data: {} };
      case 'resetLoginPwd': {
        const a = state.accounts.get(p.loginName);
        if (!a) return { code: '20001' };
        a.password = p.newPassword;
        return { code: '200', data: {} };
      }
      case 'balance': {
        const a = state.accounts.get(p.loginName);
        return a ? { code: '200', data: { balance: a.balance } } : { code: '20001' };
      }
      case 'deposit':
      case 'withdraw':
        return moveMoney(method, p);
      case 'transfer': {
        // docs §4.6: tradeNo, amount (negative for withdraw), balance, transferStatus 0 ok / 1 failed / 2 processing
        const t = state.transfers.get(p.transferNo);
        if (!t) return { code: '30007', message: '交易单号不存在' };
        const acc = state.accounts.get(t.loginName);
        return { code: '200', data: { tradeNo: p.transferNo, amount: t.direction === 'withdraw' ? -t.amount : t.amount, balance: acc ? acc.balance : 0, transferStatus: t.transferStatus } };
      }
      case 'forwardGame': {
        const a = state.accounts.get(p.loginName);
        if (!a) return { code: '20001' };
        if (a.password !== p.loginPassword) return { code: '20009' };
        return { code: '200', data: { url: `https://game.example/play?u=${p.loginName}&token=tok_${p.loginName}` } };
      }
      case 'fastGame': {
        const data = {};
        const existing = state.accounts.get(p.loginName);
        if (existing && existing.password !== p.loginPassword) return { code: '91111', message: '账号或密码错误' };
        if (!existing) { state.accounts.set(p.loginName, { password: p.loginPassword, balance: 0, betEnabled: true }); data.create = 'success'; }
        if (p.amount) {
          const r = moveMoney('deposit', p);
          if (r.code !== '200') return r;
          data.deposit = 'success';
        }
        data.url = `https://game.example/fast?u=${p.loginName}`;
        return { code: '200', data };
      }
      case 'enableUserBetd': {
        const a = state.accounts.get(p.loginName);
        if (!a) return { code: '20001' };
        if (p.enabled !== 0 && p.enabled !== 1) return { code: '20005' };
        a.betEnabled = p.enabled === 0;
        return { code: '200', data: { enableUserBetd: 'submit success' } };
      }
      case 'agentTableNumber': return { code: '200', data: 'PM桌台:116' };
      case 'checkMaintaince': return { code: '200', data: { timestamp: Date.now() } };
      case 'betRecord':
      case 'betHistoryRecord': {
        const size = 2;
        const page = Number(p.pageIndex) || 1;
        const rows = state.betRecords.slice((page - 1) * size, page * size);
        return { code: '200', data: { record: rows, totalPage: Math.max(1, Math.ceil(state.betRecords.length / size)) } };
      }
      default:
        return { code: '200', data: {} };
    }
  }

  const server = http.createServer((req, res) => {
    // docs §4.12: GET /api/merchant/ok — no encryption, no params
    if (req.method === 'GET' && /\/api\/merchant\/ok$/.test(req.url)) {
      state.calls.push({ method: 'ok', params: {}, headers: req.headers, url: req.url, httpMethod: 'GET' });
      const plan = nextPlan('ok');
      if (plan && plan.code) return send(res, { code: plan.code, message: 'planned' });
      return send(res, { code: '200', message: 'fine. your ip is 127.0.0.1' });
    }
    let body = '';
    req.on('data', (c) => { body += c; });
    req.on('end', async () => {
      const m = /^(?:\/api)?(?:\/data)?\/merchant\/([A-Za-z]+)(?:\/v\d)?$/.exec(req.url);
      const method = m && m[1];
      let outer;
      try { outer = JSON.parse(body); } catch (_) { return send(res, { code: '91110' }); }
      const keys = Object.keys(outer).sort().join(',');
      if (keys !== 'merchantCode,params,signature') return send(res, { code: '90001' });
      if (outer.merchantCode !== merchantCode) return send(res, { code: '93333' });
      let json;
      try { json = decrypt(outer.params); } catch (_) { return send(res, { code: '97777' }); }
      if (md5(json) !== outer.signature) return send(res, { code: '97778' });
      const p = JSON.parse(json);
      if (!/^\d{13}$/.test(String(p.timestamp))) return send(res, { code: '90005' });
      state.calls.push({ method, params: p, headers: req.headers, url: req.url });

      const plan = nextPlan(method);
      if (plan && plan.code) return send(res, { code: plan.code, message: 'planned' });
      if (plan && plan.executeThenCode) { handle(method, p); return send(res, { code: plan.executeThenCode, message: 'planned' }); }
      if (plan && plan.hangMs) {
        const result = plan.execute === false ? { code: '98888' } : handle(method, p);
        setTimeout(() => send(res, result), plan.hangMs);
        return;
      }
      if (plan && plan.data) return send(res, { code: '200', data: plan.data });
      return send(res, handle(method, p));
    });
  });

  function send(res, obj) {
    if (res.writableEnded) return;
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ message: obj.code === '200' ? 'success' : 'error', ...obj }));
  }

  return {
    state,
    plan(method, list) { state.plans.set(method, [...(state.plans.get(method) || []), ...list]); },
    reset() { state.plans.clear(); state.calls.length = 0; },
    calls(method) { return state.calls.filter((c) => c.method === method); },
    listen() { return new Promise((r) => server.listen(0, '127.0.0.1', () => r(`http://127.0.0.1:${server.address().port}`))); },
    close() { return new Promise((r) => { server.closeAllConnections?.(); server.close(() => r()); }); }
  };
}

module.exports = { createMockProvider };
