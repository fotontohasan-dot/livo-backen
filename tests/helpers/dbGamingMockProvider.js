// Fake DB Gaming provider for tests: verifies the md5-sorted-key signature on every request
// and keeps balances/orders in memory. Paths/fields are whatever the test configures.
const http = require('http');
const crypto = require('crypto');

function createMockProvider({ secret, merchantCode, paths, fields }) {
  const state = { accounts: new Map(), orders: new Map(), calls: [], failNext: {}, bets: [] };
  const md5 = (s) => crypto.createHash('md5').update(s, 'utf8').digest('hex').toUpperCase();

  function verify(body) {
    const base = Object.keys(body).filter((k) => k !== 'sign' && body[k] !== '' && body[k] !== null && body[k] !== undefined)
      .sort().map((k) => `${k}=${typeof body[k] === 'object' ? JSON.stringify(body[k]) : body[k]}`).join('&');
    return md5(`${base}&key=${secret}`) === body.sign;
  }

  const ok = (data) => ({ code: 0, msg: 'success', data });
  const err = (code, msg) => ({ code, msg });
  const opByPath = Object.fromEntries(Object.entries(paths).map(([op, p]) => [p, op]));

  const server = http.createServer((req, res) => {
    let raw = '';
    req.on('data', (c) => { raw += c; });
    req.on('end', () => {
      const body = raw ? JSON.parse(raw) : {};
      const op = opByPath[req.url];
      state.calls.push({ op, body });
      const send = (obj, status = 200) => { res.writeHead(status, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(obj)); };
      if (!op) return send(err(404, 'no such path'), 404);
      if (body[fields.merchantCode] !== merchantCode) return send(err(1001, 'bad merchant'));
      if (!verify(body)) return send(err(1002, 'bad sign'));

      const f = state.failNext[op];
      if (f) {
        delete state.failNext[op];
        if (f.apply) f.apply(body);
        if (f.type === 'hang') return; // never answer → client timeout
        if (f.type === 'http500') return send({ msg: 'boom' }, 500);
        return send(err(f.code, f.msg || 'fail'));
      }

      const acc = body[fields.account];
      switch (op) {
        case 'register':
          if (state.accounts.has(acc)) return send(err(2001, 'exists'));
          state.accounts.set(acc, { balance: 0 });
          return send(ok({ account: acc }));
        case 'login':
          if (!state.accounts.has(acc)) return send(err(2002, 'no such player'));
          return send(ok({ url: `https://game.example/play?u=${acc}&g=${body[fields.gameId] || 'lobby'}` }));
        case 'balance':
          if (!state.accounts.has(acc)) return send(err(2002, 'no such player'));
          return send(ok({ balance: state.accounts.get(acc).balance }));
        case 'deposit':
        case 'withdraw': {
          const a = state.accounts.get(acc);
          if (!a) return send(err(2002, 'no such player'));
          const amt = Number(body[fields.amount]);
          if (op === 'withdraw' && amt > a.balance) return send(err(3001, 'insufficient'));
          a.balance = Math.round((a.balance + (op === 'deposit' ? amt : -amt)) * 100) / 100;
          state.orders.set(body[fields.orderNo], { status: 'success' });
          return send(ok({ balance: a.balance }));
        }
        case 'transferQuery': {
          const o = state.orders.get(body[fields.orderNo]);
          if (!o) return send(err(4004, 'order not found'));
          return send(ok({ [fields.orderNo]: body[fields.orderNo], status: o.status }));
        }
        case 'betRecords':
          return send(ok({ list: state.bets }));
        default:
          return send(err(9999, 'unhandled'));
      }
    });
  });

  return {
    state,
    /** apply: run before answering (e.g. execute the transfer, then fail the answer) */
    failNext(op, spec) { state.failNext[op] = spec; },
    executeOrder(orderNo, acc, delta) {
      const a = state.accounts.get(acc);
      a.balance = Math.round((a.balance + delta) * 100) / 100;
      state.orders.set(orderNo, { status: 'success' });
    },
    reset() { state.calls.length = 0; state.failNext = {}; },
    listen() {
      return new Promise((resolve) => server.listen(0, '127.0.0.1', () => resolve(`http://127.0.0.1:${server.address().port}`)));
    },
    close() { return new Promise((r) => server.close(() => r())); }
  };
}

module.exports = { createMockProvider };
