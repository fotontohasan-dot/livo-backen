// লগইন করা ইউজারের রুটে মালিকের পরিচয় শুধু সেশন থেকে, আর ব্যক্তিগত টেবিলের প্রতিটা কোয়েরিতে মালিকের ঘর।
const fs = require('fs');
const path = require('path');
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const ACCESS = require('../fixtures/routeAccess.json');

const mine = routes.filter((r) => ['login', 'public'].includes((ACCESS[r.key] || '').split(' ')[0]));
const TABLES = 'bank_cards|kyc_requests|payment_requests|coin_transactions|chat_messages|bets|accumulator_bets|device_sessions|live_wallet_transfers|dbg_transfers|ticket_orders|free_?bets|predictions|notifications|refresh_tokens|vip_scratch_cards|streak_bonuses';
const PRIVATE = new RegExp(`\\b(?:FROM|UPDATE|INTO|JOIN)\\s+(?:${TABLES})\\b`, 'i');
const OWNER = /\b(user_id|sender_id|receiver_id)\b/;
const FROM_REQUEST = /req\.(?:body|query|params|headers)(?:\.|\[\s*['"])(?:user_?id|uid|sender_?id|owner_?id|account_?id|x-user[\w-]*)\b|req\.(?:get|header)\(\s*['"]x-(?:user|account|auth)/i;
const DESTRUCTURED = /\{[^{}]*\b(?:user_?id|uid|sender_?id|owner_?id)\b[^{}]*\}\s*=\s*\(?\s*req\.(?:body|query|params|headers)/i;
const strings = (src) => src.match(/`(?:[^`\\]|\\.)*`|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'/g) || [];
const unscoped = (src) => strings(src).filter((q) => /\b(SELECT|UPDATE|INSERT|DELETE)\b/.test(q) && PRIVATE.test(q) && !OWNER.test(q)).map((q) => q.replace(/\s+/g, ' ').slice(0, 120));

test('পরীক্ষাগুলো নিজে ভুল ধরতে পারে', () => {
  expect(unscoped("pool.query('SELECT * FROM bank_cards WHERE id = $1')")).toHaveLength(1);
  expect(unscoped("pool.query('SELECT id FROM bank_cards WHERE id = $1 AND user_id = $2')")).toHaveLength(0);
  for (const bad of ['req.body.user_id', 'req.query.userId', "req.headers['x-user-id']", "req.get('X-User-Id')"]) expect(FROM_REQUEST.test(bad)).toBe(true);
  expect(DESTRUCTURED.test('const { amount, userId } = req.body')).toBe(true);
});

test('ইউজারের কোনো রুট অনুরোধ থেকে ইউজারের পরিচয় নেয় না', () => {
  expect(mine.length).toBeGreaterThan(150);
  expect(mine.filter((r) => FROM_REQUEST.test(r.source || '') || DESTRUCTURED.test(r.source || '')).map((r) => r.key)).toEqual([]);
});

test('ইউজারের রুটে ব্যক্তিগত টেবিলের প্রতিটা কোয়েরি মালিকের ঘর দিয়ে বাঁধা', () => {
  // প্রোভাইডারের যাচাই করা উত্তর gateway_tran_id দিয়ে সারি খোঁজে; সেখানে ইউজারের সেশন নেই
  // লগআউট নিজের কুকির সেশন আইডি (sid) দিয়ে নিজের সারিই বন্ধ করে
  const GATEWAY = /gateway_tran_id\s*=\s*\$1|gateway_val_id|^`UPDATE device_sessions SET revoked_at = NOW\(\) WHERE sid = \$1`$/;
  const bad = mine.flatMap((r) => unscoped(r.source || '').filter((q) => !GATEWAY.test(q)).map((q) => `${r.key}: ${q}`));
  expect(bad).toEqual([]);
});

test('ব্রাউজারের কোনো পাতা অনুরোধে user_id পাঠায় না', () => {
  const dir = path.join(__dirname, '../../public/js');
  const files = fs.readdirSync(dir, { recursive: true }).filter((f) => f.endsWith('.js') && !/admin|agent/.test(f));
  expect(files.filter((f) => /[?&]user_?id=/i.test(fs.readFileSync(path.join(dir, f), 'utf8')))).toEqual([]);
});
