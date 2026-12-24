// প্রতিটা রুট × প্রতিটা পরিচয়: কে ঢুকতে পারে তা tests/fixtures/routeAccess.json-এ লেখা, আর এখানে আসল HTTP অনুরোধে
// মেলানো হয়। আসল হ্যান্ডলার চলে না (helpers/routeInventory.js); সেশন, CSRF, role, permission ও 2FA গেট আসলগুলোই।
// নতুন রুট, বা কোনো রুটের গেট বদলালে তালিকা হালনাগাদ না করা পর্যন্ত টেস্ট ব্যর্থ হবে।
// রেট-লিমিট এখানে বন্ধ, কারণ এক পরিচয় থেকে শত শত রুটে যাওয়া হয়; সীমাগুলোর নিজের টেস্ট আলাদা।
jest.mock('express-rate-limit', () => {
  const pass = () => (req, res, next) => next();
  return Object.assign(pass, jest.requireActual('express-rate-limit'), { rateLimit: pass, default: pass });
});
const { routes, PROBE_HEADER, REACHED } = require('../helpers/routeInventory'); // সবার আগে
const { pool } = require('../../db');
const { getCsrfAgent } = require('../helpers/app');
const { openWithdrawWindow } = require('../helpers/withdrawUser');
const identity = require('../helpers/routeIdentity');
const { confirmAdmin2FA, enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const liveCasino = require('../../services/liveCasinoService');
const liveWallet = require('../../services/liveCasinoWallet');
const featureFlags = require('../../services/featureFlags');
const cache = require('../../services/cache');
const rbac = require('../../services/rbac');
const { capture, register, makeAgent } = identity;
const ACCESS = require('../fixtures/routeAccess.json');

jest.setTimeout(240000);
// কনফিগ/ফিচার গেট খোলা, যাতে আটকালে সেটা অনুমতির কারণেই হয়
jest.spyOn(liveCasino, 'isConfigured').mockReturnValue(true);
jest.spyOn(liveWallet, 'getMaintenanceStatus').mockResolvedValue({ maintenance: false });
jest.spyOn(featureFlags, 'isEnabled').mockResolvedValue(true);
jest.spyOn(console, 'warn').mockImplementation(() => {});

const ruleOf = (key) => {
  const [who, ...flags] = (ACCESS[key] || '').split(' ');
  return { who, stepUp: flags[0] || null };
};
const PERMS = Object.keys(rbac.PERMISSIONS);
const isAdminRule = (who) => ['admin', 'super_admin'].includes(who) || who.split('|').every((p) => PERMS.includes(p));
const RULES = routes.map((r) => ({ ...r, ...ruleOf(r.key) }));
const adminRoutes = RULES.filter((r) => isAdminRule(r.who));

let vars = {};
const hit = (who, r, body) => identity.hit(who, r, { vars, body, headers: { [PROBE_HEADER]: '1' } });
const allows = (perms, isSuper, r) => r.who === 'admin' || isSuper || (r.who !== 'super_admin' && r.who.split('|').some((p) => perms[p] === true));

async function inBatches(items, fn, size = 1) {
  const bad = [];
  for (let i = 0; i < items.length; i += size) {
    for (const v of await Promise.all(items.slice(i, i + size).map(fn))) if (v) bad.push(v);
  }
  return bad;
}

async function admin(roleKey, { recent = true } = {}) {
  const u = await register('ram');
  await pool.query("UPDATE users SET role = 'admin', role_key = $2 WHERE id = $1", [u.id, roleKey]);
  await cache.del(`user:active:${u.id}`).catch(() => {});
  if (recent) await confirmAdmin2FA(u.agent, u.id); else await enableAdmin2FA(u.id);
  return capture(u.agent, { id: u.id });
}
/** একই অ্যাডমিনের জন্য প্রতিটা রুটে নিয়মমতো ঢোকা/আটকানো মেলে কিনা। */
const mismatch = (who, expected) => async (r) => {
  const body = r.stepUp === '+2fa' && expected(r) ? { amount: 1, twofa_code: await admin2faCode(who.id) } : undefined;
  const res = await hit(who, r, body);
  if (res.status === 429) return `${r.key} 429`;
  return (res.status === REACHED) === expected(r) ? null : `${r.key} → ${res.status} ${res.headers.location || ''}`;
};

const CUSTOM = 'route_matrix_test';
let guest, user, agentX, agentY;
require('../helpers/kycSetting').useKycRequired();

beforeAll(async () => {
  await openWithdrawWindow(); // উইথড্রর সময়সূচি নয়, অনুমতি যাচাই হয়; নইলে ফল দিনের সময়ে নির্ভর করে
  await pool.query("INSERT INTO roles (key, name, permissions) VALUES ($1, $1, '{}') ON CONFLICT (key) DO UPDATE SET permissions = '{}'", [CUSTOM]);
  guest = await capture((await getCsrfAgent('/login')).agent);
  const u = await register('rmu');
  user = await capture(u.agent, { id: u.id });
  // KYC সেটিং চালু, তাই উইথড্র রুটে পৌঁছাতে অনুমোদিত KYC লাগে
  await pool.query("INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status) VALUES ($1, 'T', 'nid', '1', 'approved')", [u.id]);
  [agentX, agentY] = [await makeAgent(), await makeAgent()];
});
afterAll(async () => {
  await pool.query("DELETE FROM site_settings WHERE key = 'withdrawal_window_mode'");
  await pool.query('UPDATE users SET role_key = NULL WHERE role_key = $1', [CUSTOM]);
  await pool.query('DELETE FROM roles WHERE key = $1', [CUSTOM]);
});

test('প্রতিটা রুট তালিকায় আছে, বাড়তি বা অজানা নিয়ম নেই', () => {
  expect(routes.length).toBeGreaterThan(500);
  expect(routes.map((r) => r.key).filter((k) => !ACCESS[k])).toEqual([]);
  expect(Object.keys(ACCESS).filter((k) => !routes.some((r) => r.key === k))).toEqual([]);
  const known = ['public', 'login', 'agent', 'provider', 'metrics'];
  expect(RULES.filter((r) => !known.includes(r.who) && !isAdminRule(r.who)).map((r) => r.key)).toEqual([]);
  expect(RULES.filter((r) => ![null, '+2fa', '+recent2fa'].includes(r.stepUp)).map((r) => r.key)).toEqual([]);
});

test('অতিথি: শুধু public রুট', async () => {
  expect(await inBatches(RULES.filter((r) => r.who !== 'public'), async (r) => ((await hit(guest, r)).status === REACHED ? r.key : null), 4)).toEqual([]);
});

test('সাধারণ ইউজার: login রুটে ঢোকে; অ্যাডমিন, এজেন্ট, প্রোভাইডার ও metrics রুটে নয়', async () => {
  vars = { code: agentX.code };
  const bad = await inBatches(RULES.filter((r) => r.who !== 'public'), async (r) => {
    const res = await hit(user, r);
    return (res.status === REACHED) === (r.who === 'login') ? null : `${r.key} → ${res.status} ${res.headers.location || ''}`;
  });
  expect(bad).toEqual([]);
});

test('এজেন্ট: নিজের প্যানেলে ঢোকে; অন্য এজেন্টের, ইউজারের বা অ্যাডমিনের রুটে নয়', async () => {
  const mine = RULES.filter((r) => r.who === 'agent');
  vars = { code: agentX.code, uid: '1' };
  expect(await inBatches(mine, async (r) => ((await hit(agentX, r)).status === REACHED ? null : r.key))).toEqual([]);
  expect(await inBatches(mine, async (r) => ((await hit(agentY, r)).status === REACHED ? r.key : null))).toEqual([]);
  expect(await inBatches(RULES.filter((r) => !['public', 'agent'].includes(r.who)),
    async (r) => ((await hit(agentX, r)).status === REACHED ? r.key : null))).toEqual([]);
  vars = {};
});

test.each([null, 'super_admin', 'admin', 'moderator', 'support', 'finance'])('অ্যাডমিন role %s: প্রতিটা অ্যাডমিন রুট', async (key) => {
  const perms = key ? (await pool.query('SELECT permissions FROM roles WHERE key = $1', [key])).rows[0].permissions : {};
  const who = await admin(key);
  expect(await inBatches(adminRoutes, mismatch(who, (r) => allows(perms, key === 'super_admin', r)))).toEqual([]);
});

test('প্রতিটা permission আলাদা: শুধু সেটা থাকলে ঢোকে, শুধু সেটা না থাকলে ঢোকে না', async () => {
  const who = await admin(CUSTOM);
  const setPerms = async (p) => {
    await pool.query('UPDATE roles SET permissions = $2 WHERE key = $1', [CUSTOM, JSON.stringify(p)]);
    await rbac.invalidateRoleCache(CUSTOM);
  };
  const bad = [];
  for (const perm of PERMS) {
    const own = adminRoutes.filter((r) => r.who.split('|').includes(perm));
    await setPerms({ [perm]: true });
    bad.push(...await inBatches(own, mismatch(who, () => true)));
    const single = own.filter((r) => !r.who.includes('|'));
    await setPerms(Object.fromEntries(PERMS.map((p) => [p, p !== perm])));
    bad.push(...await inBatches(single, mismatch(who, () => false)));
  }
  expect(bad).toEqual([]);
});

test('2FA লাগা প্রতিটা কাজ: super_admin-ও কোড ছাড়া পারে না', async () => {
  const gated = adminRoutes.filter((r) => r.stepUp);
  expect(gated.length).toBeGreaterThan(45);
  const who = await admin('super_admin', { recent: false });
  expect(await inBatches(gated, async (r) => ((await hit(who, r)).status === REACHED ? r.key : null))).toEqual([]);
});
