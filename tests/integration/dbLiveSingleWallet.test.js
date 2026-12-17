// DB Live single (seamless) wallet callbacks over real HTTP + Postgres.
const crypto = require('crypto');
const { createMockProvider } = require('../helpers/liveCasinoMockProvider');
// must load at top level: it registers its own beforeAll/afterAll (server lifecycle)
const helpers = require('../helpers/app');

const AES_KEY = 'dblive-key-16byt';
const MD5_KEY = 'dblive-md5';
const MERCHANT = '272AVA';
const mock = createMockProvider({ aesKey: AES_KEY, md5Key: MD5_KEY, merchantCode: MERCHANT });

let pool; let api; let wallet;
const created = [];

// Independent implementation of the provider side (真人单一钱包API文档 "通用API请求方式"):
// params = the JSON text itself, signature = UPPER(MD5(params + md5Key)).
// The body is built as TEXT so 19-digit ids reach the server exactly as DB Live sends them.
const md5 = (s) => crypto.createHash('md5').update(s).digest('hex').toUpperCase();
function bodyText(paramsText, { transferNo, md5Key = MD5_KEY, merchant = MERCHANT, tamper = false } = {}) {
  let sig = md5(paramsText + md5Key);
  if (tamper) sig = sig.replace(/^./, (x) => (x === 'A' ? 'B' : 'A'));
  const tn = transferNo === undefined ? '' : `"transferNo":${transferNo},`;
  return `{"merchantCode":${JSON.stringify(merchant)},"signature":"${sig}",${tn}"params":${JSON.stringify(paramsText)},"timestamp":${Date.now()}}`;
}
const post = (path, text) => helpers.freshRequest().post(`/wallet-callback/db-live${path ? '/' + path : ''}`)
  .set('Content-Type', 'application/json').send(text);
const call = (path, paramsText, opts) => post(path, bodyText(paramsText, opts));
const data = (res) => {
  expect(res.body.code).toBe(200);
  // provider verifies the response signature over the data string
  expect(res.body.signature).toBe(md5(res.body.data + MD5_KEY));
  return JSON.parse(res.body.data);
};
let seq = 0;
const bigId = () => String(BigInt('514876646998736896') + BigInt(Date.now() % 1e9) * 1000n + BigInt(++seq));

function betConfirmText(loginName, transferNo, bets, extra = '') {
  const total = bets.reduce((s, b) => s + b.amount, 0);
  const info = bets.map((b) => `{"betAmount":${b.amount},"betPointId":${b.point || 4201},"betId":${b.id}}`).join(',');
  return `{"gameTypeId":"2006","betTotalAmount":"${total}","transferNo":${transferNo},"loginName":"${loginName}",` +
    `"betTime":"1601887671770","currency":"BDT","roundNo":"GST2209262DA"${extra},"betInfo":[${info}]}`;
}
const confirm = (p, transferNo, bets, extra) => call('betConfirm', betConfirmText(p.loginName, transferNo, bets, extra), { transferNo });
const cancel = (p, transferNo, map) => call('betCancel',
  `{"gameTypeId":2006,"cancelTime":1601905304774,"transferNo":${transferNo},"loginName":"${p.loginName}","currency":"BDT",` +
  `${map ? `"betPayoutMap":${map},` : ''}"hasTransferOut":0,"roundNo":"GB0620919124"}`, { transferNo });
const payout = (p, transferNo, amount, type = 'PAYOUT', map = '') => call('gamePayout',
  `{"payoutAmount":${amount},"payoutTime":"1600497564599","gameTypeId":2001,"transferNo":${transferNo},"loginName":"${p.loginName}",` +
  `"playerId":"48100725","transferType":"${type}","betPayoutMap":${JSON.stringify(map || '{}')},"currency":"BDT","roundNo":"GST2209192DA"}`, { transferNo });
const activity = (p, transferNo, amount, payoutType, transferType) => call('activityPayout',
  `{"payoutAmount":"${amount}","payoutTime":1601909112232,"payoutType":"${payoutType}","transferNo":${transferNo},` +
  `"loginName":"${p.loginName}","playerId":9694693,"transferType":"${transferType}","hasTransferOut":0,"currency":"BDT"}`, { transferNo });

async function makePlayer(coins = 100) {
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',$3) RETURNING id`,
    ['sw_' + Date.now() + Math.random().toString(36).slice(2, 6), '6' + String(Date.now()).slice(-9) + Math.floor(Math.random() * 9), coins]
  );
  const id = r.rows[0].id;
  created.push(id);
  const { account } = await wallet.ensureAccount(id);
  return { id, loginName: account.login_name };
}
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
const txCount = async (id, type) => Number((await pool.query(
  `SELECT COUNT(*) c FROM provider_transactions WHERE provider = 'db_live' AND user_id = $1 AND type = $2`, [id, type])).rows[0].c);
const effectJobs = async (id) => (await pool.query(
  `SELECT payload FROM job_queue WHERE type = 'provider_wallet_effects' AND payload->>'userId' = $1`, [String(id)])).rows.map((r) => r.payload);

beforeAll(async () => {
  const root = await mock.listen();
  Object.assign(process.env, {
    LIVE_TRANSFER_QUERY_DELAY_MS: '0', LIVE_TRANSFER_NOTFOUND_GRACE_MS: '0', LIVE_SYNC_PAGE_DELAY_MS: '0', DB_LIVE_MIN_DEPOSIT: '1',
    DB_LIVE_API_URL: root, DB_LIVE_DATA_URL: root, DB_LIVE_MERCHANT_CODE: MERCHANT,
    DB_LIVE_SECRET_KEY: AES_KEY, DB_LIVE_MD5_KEY: MD5_KEY, DB_LIVE_PREFIX: 'swt', DB_LIVE_ODD_TYPE: '4331',
    DB_LIVE_WALLET_MODE: 'single', DB_LIVE_CURRENCY: 'BDT'
  });
  api = require('../../services/liveCasinoService');
  api.reloadConfig();
  wallet = require('../../services/liveCasinoWallet');
  ({ pool } = require('../../db'));
});

afterAll(async () => {
  for (const id of created) {
    for (const sql of ['DELETE FROM live_bad_debts WHERE user_id = $1', 'DELETE FROM live_activity_rebates WHERE user_id = $1', 'DELETE FROM live_bet_records WHERE user_id = $1', 'DELETE FROM provider_transactions WHERE user_id = $1',
      'DELETE FROM live_wallet_transfers WHERE user_id = $1', 'DELETE FROM live_casino_accounts WHERE user_id = $1',
      'DELETE FROM coin_transactions WHERE user_id = $1', 'DELETE FROM users WHERE id = $1']) {
      await pool.query(sql, [id]).catch(() => {});
    }
  }
  await mock.close();
});

describe('envelope (通用API请求方式)', () => {
  test('signature over the params text; tampered / wrong key → refused, no money moved', async () => {
    const p = await makePlayer(100);
    const tn = bigId();
    expect((await call('betConfirm', betConfirmText(p.loginName, tn, [{ id: bigId(), amount: 10 }]), { transferNo: tn, tamper: true })).body.code).toBe(90001);
    expect((await call('getBalance', `{"loginName":"${p.loginName}","currency":"BDT","stoken":""}`, { md5Key: 'nope' })).body.code).toBe(90001);
    expect((await call('getBalance', `{"loginName":"${p.loginName}"}`, { merchant: 'OTHER' })).body.code).toBe(90002);
    expect(await coins(p.id)).toBe(100);
  });

  test('DB_LIVE_SW_MD5_KEY set → either of our keys is accepted and the answer is signed with the one used', async () => {
    const SW = 'single-wallet-md5';
    process.env.DB_LIVE_SW_MD5_KEY = SW;
    api.reloadConfig();
    try {
      const p = await makePlayer(100);
      const q = `{"loginName":"${p.loginName}","currency":"BDT","stoken":""}`;
      // Single Wallet key → accepted, response signed with the same key
      const ok = await call('getBalance', q, { md5Key: SW });
      expect(ok.body.code).toBe(200);
      expect(ok.body.signature).toBe(md5(ok.body.data + SW));
      // API MD5 key (docs' 通用API请求方式) → accepted too, answered with the API key
      const api2 = await call('getBalance', q);
      expect(api2.body.code).toBe(200);
      expect(api2.body.signature).toBe(md5(api2.body.data + MD5_KEY));
      // any other key → refused
      expect((await call('getBalance', q, { md5Key: 'nope' })).body.code).toBe(90001);
    } finally {
      delete process.env.DB_LIVE_SW_MD5_KEY;
      api.reloadConfig();
    }
  });

  test('encrypted params signed as sent (ciphertext + key) → accepted', async () => {
    const p = await makePlayer(100);
    const plain = `{"loginName":"${p.loginName}","currency":"BDT","stoken":""}`;
    const cipher = api.aesEncrypt(plain, AES_KEY, api.getConfig());
    const res = await post('getBalance', `{"merchantCode":"${MERCHANT}","signature":"${md5(cipher + MD5_KEY)}","params":${JSON.stringify(cipher)},"timestamp":${Date.now()}}`);
    expect(data(res).loginName).toBe(p.loginName);
  });

  test('error responses carry only code + message (no data, no signature)', async () => {
    const r = await call('getBalance', '{"loginName":"nobody_here","currency":"BDT","stoken":""}');
    expect(r.status).toBe(200);
    expect(r.body).toEqual({ code: 1000, message: '会员不存在' });
    expect((await post('getBalance', 'not json')).body.code).toBe(90000);
    expect((await post('getBalance', '{"merchantCode":"272AVA"}')).body.code).toBe(90000);
  });

  test('AES-encrypted params are still accepted (compatibility)', async () => {
    const p = await makePlayer(42);
    const json = `{"loginName":"${p.loginName}","currency":"BDT","stoken":""}`;
    const c = crypto.createCipheriv('aes-128-ecb', Buffer.from(AES_KEY), null);
    const enc = Buffer.concat([c.update(json, 'utf8'), c.final()]).toString('base64');
    const body = JSON.stringify({ merchantCode: MERCHANT, params: enc, signature: md5(json + MD5_KEY), timestamp: Date.now() });
    expect(data(await post('getBalance', body))).toEqual({ loginName: p.loginName, balance: 42 });
  });

  test('no session / CSRF needed; interface recognised without a path suffix', async () => {
    const p = await makePlayer(7);
    expect(data(await call('', `{"loginName":"${p.loginName}","currency":"BDT","stoken":""}`))).toEqual({ loginName: p.loginName, balance: 7 });
  });
});

describe('§4.1 getBalance / §4.2 getBatchBalance', () => {
  test('balance with 4-decimal precision', async () => {
    const p = await makePlayer(123.45);
    expect(data(await call('getBalance', `{"loginName":"${p.loginName}","currency":"BDT","stoken":""}`))).toEqual({ loginName: p.loginName, balance: 123.45 });
  });

  test('DB Live sends the name lower-cased → same player, answered with the name as sent', async () => {
    const p = await makePlayer(55);
    const lower = p.loginName.toLowerCase();
    expect(data(await call('getBalance', `{"loginName":"${lower}","currency":"BDT"}`))).toEqual({ loginName: lower, balance: 55 });
    expect(data(await call('getBatchBalance', `{"loginNames":["${lower}"],"currency":"BDT"}`))).toEqual([{ loginName: lower, balance: 55 }]);
  });

  test('batch: up to 7 names; unknown or banned accounts → 0', async () => {
    const a = await makePlayer(10); const b = await makePlayer(20); const c = await makePlayer(30);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [c.id]);
    const out = data(await call('getBatchBalance', `{"loginNames":["${a.loginName}","${b.loginName}","ghost_x","${c.loginName}"],"stokens":[],"currency":"BDT"}`));
    expect(out).toEqual([
      { loginName: a.loginName, balance: 10 }, { loginName: b.loginName, balance: 20 },
      { loginName: 'ghost_x', balance: 0 }, { loginName: c.loginName, balance: 0 }
    ]);
    const eight = JSON.stringify(Array.from({ length: 8 }, (_, i) => `n${i}`));
    expect((await call('getBatchBalance', `{"loginNames":${eight},"currency":"BDT"}`)).body.code).toBe(90000);
  });
});

describe('§4.3 betConfirm', () => {
  test('debits all bets; realBetInfo echoes 19-digit betIds exactly; retry does not debit again', async () => {
    const p = await makePlayer(200);
    const tn = bigId(); const ids = [bigId(), bigId(), bigId()];
    const bets = [{ id: ids[0], amount: 20, point: 4201 }, { id: ids[1], amount: 2, point: 4202 }, { id: ids[2], amount: 5, point: 4203 }];
    const r1 = await confirm(p, tn, bets);
    const d = data(r1);
    expect(d).toMatchObject({ balance: 173, loginName: p.loginName, realBetAmount: 27 });
    // raw text keeps the exact digits (JSON.parse would round them)
    for (const id of ids) expect(r1.body.data).toContain(`"betId":${id}`);
    const r2 = await confirm(p, tn, bets);
    expect(r2.body.data).toBe(r1.body.data);
    expect(await coins(p.id)).toBe(173);
    expect(await txCount(p.id, 'bet')).toBe(3);
  });

  test('one bet and not enough money → 1002 余额不足', async () => {
    const p = await makePlayer(5);
    const r = await confirm(p, bigId(), [{ id: bigId(), amount: 10 }]);
    expect(r.body).toEqual({ code: 1002, message: '余额不足' });
    expect(await coins(p.id)).toBe(5);
  });

  test('several bets, not enough for all → the ones that fit, in order (partial success)', async () => {
    const p = await makePlayer(30);
    const a = bigId(); const b = bigId(); const c = bigId();
    const r = await confirm(p, bigId(), [{ id: a, amount: 20 }, { id: b, amount: 15 }, { id: c, amount: 5 }]);
    const d = data(r);
    expect(d.realBetAmount).toBe(25);
    expect(d.balance).toBe(5);
    expect(r.body.data).toContain(`"betId":${a}`);
    expect(r.body.data).not.toContain(`"betId":${b}`);
    expect(r.body.data).toContain(`"betId":${c}`);
  });

  test('betTotalAmount must equal the betInfo sum; currency must match', async () => {
    const p = await makePlayer(100);
    const tn = bigId();
    const bad = betConfirmText(p.loginName, tn, [{ id: bigId(), amount: 10 }]).replace('"betTotalAmount":"10"', '"betTotalAmount":"11"');
    expect((await call('betConfirm', bad, { transferNo: tn })).body.code).toBe(90000);
    const usd = betConfirmText(p.loginName, tn, [{ id: bigId(), amount: 10 }]).replace('"currency":"BDT"', '"currency":"USD"');
    expect((await call('betConfirm', usd, { transferNo: tn })).body.code).toBe(90005);
    expect(await coins(p.id)).toBe(100);
  });

  test('10 concurrent confirms of 30 on 100: exactly 3 succeed, never negative', async () => {
    const p = await makePlayer(100);
    const res = await Promise.all(Array.from({ length: 10 }, () => confirm(p, bigId(), [{ id: bigId(), amount: 30 }])));
    expect(res.filter((r) => r.body.code === 200)).toHaveLength(3);
    expect(res.filter((r) => r.body.code === 1002)).toHaveLength(7);
    expect(await coins(p.id)).toBe(10);
  });

  test('banned player cannot bet; stake is not counted as turnover', async () => {
    const p = await makePlayer(100);
    await confirm(p, bigId(), [{ id: bigId(), amount: 10 }]);
    expect(await effectJobs(p.id)).toHaveLength(0);
    await pool.query('UPDATE users SET is_banned = true WHERE id = $1', [p.id]);
    expect((await confirm(p, bigId(), [{ id: bigId(), amount: 10 }])).body.code).toBe(90003);
  });
});

describe('§4.4 betCancel', () => {
  test('no betPayoutMap → every bet of the transferNo is refunded once; retry reports the processed amount', async () => {
    const p = await makePlayer(100);
    const tn = bigId();
    await confirm(p, tn, [{ id: bigId(), amount: 20 }, { id: bigId(), amount: 5 }]);
    const a = data(await cancel(p, tn));
    expect(a).toEqual({ balance: 100, rollbackAmount: 25, loginName: p.loginName });
    const b = data(await cancel(p, tn));
    expect(b).toEqual({ balance: 100, rollbackAmount: 25, loginName: p.loginName });
    expect(await coins(p.id)).toBe(100);
    expect(await txCount(p.id, 'rollback')).toBe(2);
  });

  test('betPayoutMap → only the listed bet and amount', async () => {
    const p = await makePlayer(100);
    const tn = bigId(); const keep = bigId(); const drop = bigId();
    await confirm(p, tn, [{ id: keep, amount: 30 }, { id: drop, amount: 10 }]);
    const d = data(await cancel(p, tn, `{"${drop}":10.000000}`));
    expect(d).toMatchObject({ balance: 70, rollbackAmount: 10 });
    expect(await coins(p.id)).toBe(70);
  });

  test('unknown transferNo → success with 0, and the late betConfirm is refused', async () => {
    const p = await makePlayer(100);
    const tn = bigId();
    expect(data(await cancel(p, tn))).toEqual({ balance: 100, rollbackAmount: 0, loginName: p.loginName });
    expect((await confirm(p, tn, [{ id: bigId(), amount: 10 }])).body.code).toBe(90004);
    expect(await coins(p.id)).toBe(100);
  });

  test('after a refused (1002) confirm, cancel answers 0', async () => {
    const p = await makePlayer(1);
    const tn = bigId();
    await confirm(p, tn, [{ id: bigId(), amount: 10 }]);
    expect(data(await cancel(p, tn)).rollbackAmount).toBe(0);
    expect(await coins(p.id)).toBe(1);
  });
});

describe('§4.5 gamePayout', () => {
  test('PAYOUT credits once (transferNo is the outer field); retry returns the same answer', async () => {
    const p = await makePlayer(10);
    const tn = bigId();
    const a = await payout(p, tn, 390);
    expect(data(a)).toEqual({ realAmount: 390, balance: 400, loginName: p.loginName, badAmount: 0 });
    const b = await payout(p, tn, 390);
    expect(b.body.data).toBe(a.body.data);
    expect(await coins(p.id)).toBe(400);
  });

  test('payout 0 (lost bet) is accepted', async () => {
    const p = await makePlayer(10);
    expect(data(await payout(p, bigId(), 0))).toEqual({ realAmount: 0, balance: 10, loginName: p.loginName, badAmount: 0 });
  });

  test('REPAYOUT negative within balance → deducted, no bad debt', async () => {
    const p = await makePlayer(200);
    expect(data(await payout(p, bigId(), -150.5, 'REPAYOUT'))).toEqual({ realAmount: -150.5, balance: 49.5, loginName: p.loginName, badAmount: 0 });
  });

  test('CANCEL negative beyond balance → take what is there, record the rest as bad debt', async () => {
    const p = await makePlayer(60);
    const tn = bigId();
    const d = data(await payout(p, tn, -100, 'CANCEL'));
    expect(d).toEqual({ realAmount: -60, balance: 0, loginName: p.loginName, badAmount: 40 });
    const debt = (await pool.query('SELECT * FROM live_bad_debts WHERE transfer_no = $1', [tn])).rows[0];
    expect(debt).toMatchObject({ user_id: p.id, transfer_type: 'CANCEL', status: 'open' });
    expect(Number(debt.bad_amount)).toBe(40);
    expect(await coins(p.id)).toBe(0);
    await pool.query('DELETE FROM live_bad_debts WHERE user_id = $1', [p.id]);
  });
});

describe('§4.6 activityPayout', () => {
  test('DEDUCTION (dealer tip) is all-or-nothing; ROLLBACK with the same transferNo refunds once', async () => {
    const p = await makePlayer(150);
    const tn = bigId();
    expect(data(await activity(p, tn, '-101.0000', 'DEDUCTION', 'DEDUCTION_DEADLER'))).toEqual({ balance: 49, realAmount: -101, badAmount: 0, loginName: p.loginName });
    expect((await activity(p, bigId(), '-50', 'DEDUCTION', 'DEDUCTION_ANCHOR')).body).toEqual({ code: 1002, message: '余额不足' });
    expect(data(await activity(p, tn, '101', 'ROLLBACK', 'ROLLBACK_DEADLER')).realAmount).toBe(101);
    expect(data(await activity(p, tn, '101', 'ROLLBACK', 'ROLLBACK_DEADLER')).balance).toBe(150);
    expect(await coins(p.id)).toBe(150);
    expect(await effectJobs(p.id)).toHaveLength(0); // a tip is not turnover
  });

  test('ROLLBACK before the DEDUCTION → 0, and the late deduction is refused', async () => {
    const p = await makePlayer(100);
    const tn = bigId();
    expect(data(await activity(p, tn, '20', 'ROLLBACK', 'ROLLBACK_ANCHOR')).realAmount).toBe(0);
    expect((await activity(p, tn, '-20', 'DEDUCTION', 'DEDUCTION_ANCHOR')).body.code).toBe(90004);
    expect(await coins(p.id)).toBe(100);
  });

  test('PAYOUT (red envelope) credits once', async () => {
    const p = await makePlayer(0);
    const tn = bigId();
    await activity(p, tn, '12.31', 'PAYOUT', 'PAYOUT_RED_ENVELOPE');
    expect(data(await activity(p, tn, '12.31', 'PAYOUT', 'PAYOUT_RED_ENVELOPE'))).toEqual({ balance: 12.31, realAmount: 12.31, badAmount: 0, loginName: p.loginName });
    expect(await coins(p.id)).toBe(12.31);
  });
});

describe('§4.7 playerbetting / §4.8 activityRebate', () => {
  test('bet records are stored once and validBetAmount (not stake) feeds turnover once', async () => {
    const p = await makePlayer(0);
    const recId = bigId();
    const text = `{"gamePayout":{"transferNo":${bigId()},"transferType":"PAYOUT","gameTypeId":2001,"roundNo":"G994223318C2","playerId":675959,` +
      `"loginName":"${p.loginName}","payoutTime":1648707462506,"payoutAmount":427.5,"currency":"BDT"},"bettingRecordList":[{"id":${recId},` +
      `"playerId":675959,"playerName":"${p.loginName}","agentId":33680,"betAmount":250.000000,"validBetAmount":237.500000,"netAmount":237.500000,` +
      `"beforeAmount":0,"gameTypeId":2001,"platformId":3,"betStatus":1,"betFlag":0,"betPointId":3001,"judgeResult":"6:29:29;21:47","currency":"BDT",` +
      `"tableCode":"994","roundNo":"G994223318C2","recordType":1,"betPointName":"庄","gameTypeName":"经典百家乐","payAmount":487.500000}]}`;
    const a = await call('playerbetting', text);
    expect(data(a)).toEqual({ merchantCode: MERCHANT });
    await call('playerbetting', text);
    const row = (await pool.query('SELECT * FROM live_bet_records WHERE bet_id = $1', [recId])).rows[0];
    expect(row).toMatchObject({ user_id: p.id, is_settled: true, is_void: false });
    expect(Number(row.valid_bet_amount)).toBe(237.5);
    expect(row.effects_applied_at).not.toBeNull();
    const jobs = (await effectJobs(p.id)).filter((j) => j.kind === 'bet');
    expect(jobs).toEqual([expect.objectContaining({ amount: 237.5, category: 'live' })]);
    expect(await coins(p.id)).toBe(0); // records never move money
  });

  test('নামের বড়-ছোট হাত না মিললেও (আসল সাইট: অ্যাকাউন্ট GL6H8A11, DB পাঠায় gl6h8a11) রেকর্ড ইউজারে বসে ও হিসাবে গোনা হয়', async () => {
    const p = await makePlayer(0);
    await pool.query('UPDATE live_casino_accounts SET login_name = UPPER(login_name) WHERE user_id = $1', [p.id]);
    const lower = p.loginName.toLowerCase();
    const recId = bigId();
    const text = `{"gamePayout":{"transferNo":${bigId()},"transferType":"PAYOUT","gameTypeId":2001,"roundNo":"G994223318C3","playerId":675960,` +
      `"loginName":"${lower}","payoutTime":1648707462506,"payoutAmount":0,"currency":"BDT"},"bettingRecordList":[{"id":${recId},` +
      `"playerId":675960,"playerName":"${lower}","betAmount":100.000000,"validBetAmount":100.000000,"netAmount":-100.000000,` +
      `"gameTypeId":2001,"betStatus":1,"betFlag":0,"betPointId":3001,"currency":"BDT","tableCode":"994","roundNo":"G994223318C3","payAmount":0}]}`;
    expect(data(await call('playerbetting', text))).toEqual({ merchantCode: MERCHANT });
    const row = (await pool.query('SELECT user_id, is_settled, effects_applied_at FROM live_bet_records WHERE bet_id = $1', [recId])).rows[0];
    expect(row.user_id).toBe(p.id);
    expect(row.effects_applied_at).not.toBeNull();
  });

  test('activityRebate records are stored once and move no money', async () => {
    const p = await makePlayer(5);
    const detail = bigId();
    const text = `[{"detailId":${detail},"activityType":9,"agentId":33680,"agentCode":"7SMRQ","playerId":675959,"loginName":"${p.loginName}",` +
      `"activityId":20220325172401,"activityName":"玩法返利活动","createdTime":"2022-03-31 14:17:42","rewardAmount":90.0000000000}]`;
    expect(data(await call('activityRebate', text, { transferNo: bigId() }))).toEqual({ merchantCode: MERCHANT });
    await call('activityRebate', text);
    const rows = (await pool.query('SELECT * FROM live_activity_rebates WHERE detail_id = $1', [detail])).rows;
    expect(rows).toHaveLength(1);
    expect(rows[0]).toMatchObject({ user_id: p.id, activity_type: 9 });
    expect(await coins(p.id)).toBe(5);
    await pool.query('DELETE FROM live_activity_rebates WHERE detail_id = $1', [detail]);
  });
});

describe('non-BDT sub-merchant', () => {
  test('amounts converted with DB_LIVE_RATE', async () => {
    process.env.DB_LIVE_CURRENCY = 'LGC'; process.env.DB_LIVE_RATE = '2'; api.reloadConfig();
    try {
      const p = await makePlayer(100);
      expect(data(await call('getBalance', `{"loginName":"${p.loginName}","currency":"LGC","stoken":""}`)).balance).toBe(200);
      const tn = bigId();
      const r = await call('betConfirm', betConfirmText(p.loginName, tn, [{ id: bigId(), amount: 21 }]).replace('"currency":"BDT"', '"currency":"LGC"'), { transferNo: tn });
      expect(data(r).balance).toBe(179);
      expect(await coins(p.id)).toBe(89.5);
    } finally {
      process.env.DB_LIVE_CURRENCY = 'BDT'; delete process.env.DB_LIVE_RATE; api.reloadConfig();
    }
  });
});

describe('single mode blocks transfers', () => {
  test('deposit/withdraw are refused; launch moves no money', async () => {
    const p = await makePlayer(100);
    await expect(wallet.depositToLive({ userId: p.id, amount: 10 })).rejects.toMatchObject({ code: 'SINGLE_WALLET_MODE' });
    const dbLive = require('../../services/dbLiveService');
    const out = await dbLive.launchGame({ id: p.id }, { isMobile: true, gameTypeId: '2001' });
    expect(out.url).toMatch(/^https:\/\/game\.example/);
    expect(out.walletMode).toBe('single');
    expect(mock.calls('forwardGame').pop().url).toBe('/api/merchant/forwardGame/v2'); // docs §4.9 v2 (no oddType)
    expect(await coins(p.id)).toBe(100);
    const fwd = mock.calls('forwardGame').pop().params;
    expect(fwd).toMatchObject({ gameTypeId: 2001, deviceType: 2, lang: 1, playerLanguageV2: 'en' });
    expect(fwd.oddType).toBeUndefined();
    expect(fwd.backurl).toMatch(/\/games\?from=db-live$/);
  });
});

describe('যেকোনো হেডারেও বডি পড়া যায় (DB-র অভিযোগ: betConfirm-এ 90000 "request body could not be read")', () => {
  const zlib = require('zlib');
  const raw = (path, buf, headers) => {
    let r = helpers.freshRequest().post(`/wallet-callback/db-live/${path}`);
    for (const [k, v] of Object.entries(headers)) r = r.set(k, v);
    return r.serialize((x) => x).send(buf); // বাইট যেমন আছে তেমন পাঠানো (superagent যেন JSON-এ না মোড়ে)
  };
  test.each([
    ['Content-Encoding: UTF-8 (জাভা ক্লায়েন্টের সাধারণ ভুল)', { 'Content-Type': 'application/json', 'Content-Encoding': 'UTF-8' }],
    ['অচেনা charset', { 'Content-Type': 'application/json;charset=x-unknown' }],
    ['Content-Type নেই', {}]
  ])('%s → সফল betConfirm, টাকা একবার কাটে', async (_label, headers) => {
    const p = await makePlayer(100);
    const tn = bigId();
    const text = bodyText(betConfirmText(p.loginName, tn, [{ id: bigId(), amount: 10 }]), { transferNo: tn });
    const res = await raw('betConfirm', Buffer.from(text, 'utf8'), headers);
    expect(res.body.code).toBe(200);
    expect(await coins(p.id)).toBe(90);
  });

  test('gzip করা বডিও পড়া যায়', async () => {
    const p = await makePlayer(50);
    const text = bodyText(`{"loginName":"${p.loginName}"}`);
    const res = await raw('getBalance', zlib.gzipSync(Buffer.from(text, 'utf8')), { 'Content-Type': 'application/json', 'Content-Encoding': 'gzip' });
    expect(res.body.code).toBe(200);
    expect(JSON.parse(res.body.data).balance).toBe(50);
  });
});
