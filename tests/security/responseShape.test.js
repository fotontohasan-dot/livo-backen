// JSON উত্তরে পুরো DB সারি পাঠানো যায় না, ইউজারের কোয়েরিতে SELECT * নেই, আর প্রতিটা JSON রুট ও Socket event
// config/responseSchemas.json-এ আছে। তালিকার বাইরের ঘর উত্তর থেকে বাদ যায়।
const fs = require('fs');
const path = require('path');
const parser = require('@babel/parser');
const traverse = require('@babel/traverse').default;
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const { filter, guardBus, SCHEMAS } = require('../../services/responseGuard');
const ACCESS = require('../fixtures/routeAccess.json');

const ROOT = path.join(__dirname, '../..');
const files = (dir) => fs.readdirSync(path.join(ROOT, dir)).filter((f) => f.endsWith('.js')).map((f) => `${dir}/${f}`);
const SOURCES = ['app.js', ...files('routes'), ...files('middleware'), ...files('services')];
const parse = (src) => parser.parse(src, { sourceType: 'script', allowReturnOutsideFunction: true });

/** JSON-এ সরাসরি DB সারি বা সারির স্প্রেড */
function rawRows(src) {
  const bad = [];
  const isRows = (n) => n && n.type === 'MemberExpression' && !n.computed && n.property.name === 'rows';
  const isRow = (n) => n && n.type === 'MemberExpression' && n.computed && isRows(n.object);
  const check = (n) => {
    if (!n) return;
    if (isRows(n) || isRow(n)) return void bad.push(n.loc.start.line);
    if (n.type === 'ArrayExpression') return void n.elements.forEach(check);
    if (n.type === 'ConditionalExpression') { check(n.consequent); check(n.alternate); return; }
    if (n.type === 'LogicalExpression') { if (n.operator !== '&&') check(n.left); check(n.right); return; }
    if (n.type === 'CallExpression' && n.callee.type === 'MemberExpression' && /^(filter|slice|reverse|sort|concat)$/.test(n.callee.property.name)) return void check(n.callee.object);
    if (n.type === 'ObjectExpression') {
      n.properties.forEach((p) => {
        if (p.type === 'SpreadElement') { check(p.argument); if (p.argument.type === 'Identifier' && /^(row|user|u|account|session)$/.test(p.argument.name)) bad.push(p.loc.start.line); }
        else check(p.value);
      });
    }
  };
  traverse(parse(src), {
    CallExpression(p) {
      const c = p.node.callee;
      if (c.type === 'MemberExpression' && ['json', 'jsonp', 'emit'].includes(c.property.name)) p.node.arguments.forEach(check);
    }
  });
  return bad;
}

/** SELECT * যেখানে সত্যিকারের টেবিল থেকে পড়া হয়: বদলের আগে লক করা সারি, সাব-কোয়েরি ও একই কোয়েরির WITH-নাম বাদ */
function selectStars(src) {
  const queries = [];
  traverse(parse(src), {
    StringLiteral(p) { queries.push(p.node.value); },
    TemplateLiteral(p) { queries.push(p.node.quasis.map((q) => q.value.cooked).join(' ? ')); }
  });
  return queries.flatMap((q) => {
    if (!/\bSELECT\b/.test(q) || /FOR (UPDATE|SHARE)/.test(q)) return [];
    const ctes = new Set([...q.matchAll(/(\w+)\s+AS\s*(?:MATERIALIZED\s*)?\(/gi)].map((m) => m[1]).concat('rows')); // rows: betHistory.js-এর unifiedSql()
    // ধরন: 'table' = আসল টেবিলের সব ঘর; 'inner' = সেটাই সাব-কোয়েরির ভেতরে; 'derived' = নিজের বানানো তালিকা থেকে
    const kinds = [...q.matchAll(/SELECT\s+(?:DISTINCT\s+)?(\*|(\w+)\.\*)/g)].map((m) => {
      const from = new RegExp(m[2] ? `(\\(|\\)|\\w+)\\s+(?:AS\\s+)?${m[2]}\\b` : 'FROM\\s+(\\(|\\w+)').exec(q.slice(m.index + m[0].length));
      if (from && ('()'.includes(from[1]) || ctes.has(from[1]))) return 'derived';
      return /\(\s*$/.test(q.slice(0, m.index)) ? 'inner' : 'table';
    });
    const bad = kinds.includes('table') || (kinds.includes('inner') && kinds.includes('derived'));
    return bad ? [q.replace(/\s+/g, ' ').trim().slice(0, 90)] : [];
  });
}

test('পরীক্ষাগুলো নিজে ভুল ধরতে পারে', () => {
  for (const code of ['res.json(r.rows)', 'res.json(r.rows[0])', 'res.json({ user: r.rows[0] })', 'res.json({ ...r.rows[0] })', 'res.json({ ...row })', 'res.json({ a: r.rows.filter(f).slice(0, 2) })', 'io.to(x).emit("e", r.rows[0])']) {
    expect([code, rawRows(code).length]).toEqual([code, 1]);
  }
  expect(rawRows('res.json({ id: r.rows[0].id, list: r.rows.map(pub) })')).toEqual([]);
  for (const [q, n] of [['SELECT * FROM users WHERE id = $1', 1], ['SELECT u.*, b.id FROM users u JOIN bets b ON true', 1], ['SELECT * FROM users WHERE id = $1 FOR UPDATE', 0],
    ['WITH r AS (SELECT id FROM bets) SELECT * FROM r', 0], ['SELECT h.* FROM (SELECT id FROM bets) h', 0],
    ['SELECT id FROM (SELECT *, 1 AS rn FROM matches) x', 0], ['SELECT * FROM (SELECT * FROM users) x', 1]]) expect([q, selectStars(`db.query(${JSON.stringify(q)})`).length]).toEqual([q, n]);
});

test('কোনো JSON উত্তর বা Socket event-এ কাঁচা DB সারি নেই', () => {
  const bad = SOURCES.flatMap((f) => rawRows(fs.readFileSync(path.join(ROOT, f), 'utf8')).map((l) => `${f}:${l}`));
  expect(bad).toEqual([]);
});

test('ইউজারের রুট ও পড়ার সার্ভিসে SELECT * নেই', () => {
  const READERS = ['accumulator', 'freebet', 'loyalty', 'cashback', 'wheel', 'announcements', 'referral', 'missions', 'dailyReward', 'betHistory',
    'streak', 'badges', 'rewardBadges', 'contest', 'periodicReward', 'social', 'betStats', 'referralRewards', 'supportReports', 'homeCasino'].map((s) => `services/${s}.js`);
  // auth: নিজের সেশন তৈরির সারি utils/sessionUser.js ছেঁকে নেয়; payment-এর একটাই লক করা সারি FOR UPDATE
  const user = files('routes').filter((f) => !/routes\/(admin|dbGamingAdmin|auth|scorpioAdmin|dbLiveAdmin)/.test(f));
  const bad = [...user, ...READERS].flatMap((f) => selectStars(fs.readFileSync(path.join(ROOT, f), 'utf8')).map((q) => `${f}: ${q.replace(/\s+/g, ' ').slice(0, 80)}`));
  expect(bad).toEqual([]);
});

test('প্রতিটা JSON রুট তালিকায় আছে; ** শুধু অ্যাডমিনের রুটে', () => {
  const json = routes.filter((r) => /res(?:\.status\([^)]*\))?\s*\.json\(/.test(r.source || ''));
  expect(json.length).toBeGreaterThan(150);
  expect(json.map((r) => r.key).filter((k) => !SCHEMAS.routes[k])).toEqual([]);
  const keys = new Set(routes.map((r) => r.key));
  expect(Object.keys(SCHEMAS.routes).filter((k) => k !== 'middleware' && !keys.has(k))).toEqual([]);
  const open = Object.entries(SCHEMAS.routes).filter(([, f]) => f.some((x) => /\*\*/.test(x))).map(([k]) => k);
  expect(open.filter((k) => ['login', 'public', 'agent', 'provider'].includes((ACCESS[k] || 'public').split(' ')[0]))).toEqual([]);
});

test('তালিকায় কোনো গোপন ঘর নেই', () => {
  const SECRET = /(^|[.\]])(password\w*|transaction_password|withdraw_pin\w*|totp_\w+|reset_token|verification_token|token_hash|code_hash|key_hash|api_?secret|secret|secret_key|google_id|telegram_user_id|response_payload|idempotency_key|bot_token\w*)$/i;
  const all = [...Object.entries(SCHEMAS.routes), ...Object.entries(SCHEMAS.events)].flatMap(([k, f]) => f.filter((x) => SECRET.test(x)).map((x) => `${k}: ${x}`));
  expect(all).toEqual([]);
});

describe('তালিকার বাইরের ঘর', () => {
  const quiet = () => jest.spyOn(console, 'error').mockImplementation(() => {});
  const took = () => globalThis.__responseGuardViolations.splice(0);

  test('প্রতিটা রুট ও event-এ বাড়তি ঘর বাদ যায় ও ধরা পড়ে; লগে মান থাকে না', () => {
    const log = quiet();
    const missed = [];
    for (const [kind, map] of [['routes', SCHEMAS.routes], ['events', SCHEMAS.events]]) {
      for (const key of Object.keys(map)) {
        if (map[key].includes('**')) continue;
        const out = filter(kind, key, { success: true, sneaky_field: 'SENTINEL-VALUE' });
        if ('sneaky_field' in out || !took().some((v) => v === `${key}: sneaky_field`)) missed.push(key);
      }
    }
    expect(missed).toEqual([]);
    expect(JSON.stringify(log.mock.calls)).not.toContain('SENTINEL-VALUE');
    log.mockRestore();
  });

  test('ভেতরের তালিকার বাড়তি ঘরও বাদ যায়, বাকি উত্তর অক্ষত', () => {
    const log = quiet();
    const row = { id: 1, message: 'hi', sender_id: 5, email: 'x@example.test' };
    const out = filter('routes', 'GET /chat/history', [row]);
    expect(out).toEqual([{ id: 1, message: 'hi', sender_id: 5 }]);
    expect(row.email).toBe('x@example.test'); // আসল অবজেক্ট বদলায় না
    expect(took()).toEqual(['GET /chat/history: [].email']);
    log.mockRestore();
  });

  test('Socket event-এও একই', () => {
    const log = quiet();
    const sent = [];
    const bus = { to: () => bus, in: () => bus, emit: (e, p) => sent.push([e, p]) };
    guardBus(bus).to('user:1').emit('badges:update', { reward: 1, mission: 0, message: 2, total: 3, phone: '017' });
    expect(sent).toEqual([['badges:update', { reward: 1, mission: 0, message: 2, total: 3 }]]);
    expect(took()).toEqual(['badges:update: phone']);
    log.mockRestore();
  });

  test('তারিখ, খালি তালিকা ও null বদলায় না', () => {
    const body = { success: true, transfers: [] };
    expect(filter('routes', 'GET /api/live-casino/transfers', body)).toBe(body);
    const at = new Date();
    expect(filter('events', 'support_status', { status: null }).status).toBeNull();
    expect(filter('events', 'admin_alert', { type: 'chat', title: '', message: '', createdAt: at }).createdAt).toBe(at);
  });
});
