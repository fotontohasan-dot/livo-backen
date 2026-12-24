// ব্রাউজারে যাওয়া বিল্ড-করা JS/অ্যাসেটে কোনো গোপন মান নেই তা যাচাই (C — ব্রাউজারে গোপন কিছু নেই)।
// বিল্ড স্ক্রিপ্ট (scripts/buildClientJs.js) env-এ sentinel গোপন মান দিয়ে চালানো হয়; তারপর সম্পূর্ণ
// বিল্ড-আউটপুট (build/public, build/assets — SW ও vendor সহ) scan করে দেখা হয়:
//   • কোনো sentinel env মান bundle-এ ঢোকেনি (env ইনলাইন হয় না),
//   • scanSecrets-এর কোনো credential প্যাটার্ন নেই (key/token/hash/DB-ঠিকানা)।
// scanSecrets.js নিজে build/ ডিরেক্টরি skip করে, তাই এই টেস্ট সেই ফাঁকটা পূরণ করে।
const fs = require('node:fs');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { scanText } = require('../../scripts/scanSecrets');

jest.setTimeout(180000);
const ROOT = path.join(__dirname, '..', '..');
const BUILD_DIR = path.join(ROOT, 'build');

// বিল্ডের সময় env-এ বসানো চেনা-যায় এমন গোপন মান; ব্রাউজারের JS process.env পড়ে না,
// তাই এগুলোর একটিও বিল্ড-আউটপুটে থাকা উচিত নয়।
// মানগুলো ইচ্ছাকৃতভাবে চেনা-যায় কিন্তু কোনো আসল-credential আকার নয় (নইলে scanSecrets নিজেই
// এই টেস্ট-ফাইলটাকেই credential হিসেবে ধরবে)। উদ্দেশ্য: env-এর এই মান একটিও যেন বিল্ড-আউটপুটে না যায়।
const SENTINELS = {
  SESSION_SECRET: 'LEAKCANARY-session-do-not-ship-0123456789',
  DATABASE_URL: 'LEAKCANARY-dburl-do-not-ship-0123456789',
  REDIS_URL: 'LEAKCANARY-redisurl-do-not-ship-0123456789',
  TELEGRAM_BOT_TOKEN: 'LEAKCANARY-telegram-do-not-ship-0123456789',
  JWT_SECRET: 'LEAKCANARY-jwt-do-not-ship-0123456789',
  SSLCZ_STORE_PASSWD: 'LEAKCANARY-sslcz-do-not-ship-0123456789'
};
const SENTINEL_VALUES = Object.values(SENTINELS);

function walk(dir, out = []) {
  if (!fs.existsSync(dir)) return out;
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, e.name);
    if (e.isDirectory()) walk(full, out);
    else if (/\.(m?js|json|html|txt|map)$/i.test(e.name)) out.push(full);
  }
  return out;
}

beforeAll(() => {
  // sentinel গোপন মান env-এ রেখে ব্রাউজার-JS বিল্ড (build/ ওভাররাইট হয়; CI-র আসল বিল্ড পরে আবার করে)
  execFileSync(process.execPath, ['scripts/buildClientJs.js'], {
    cwd: ROOT, stdio: ['ignore', 'pipe', 'pipe'],
    env: { ...process.env, ...SENTINELS }
  });
});

test('বিল্ড-আউটপুট আদৌ তৈরি হয়েছে (ফাঁকা নয়)', () => {
  const files = walk(BUILD_DIR);
  expect(files.length).toBeGreaterThan(0);
});

test('কোনো বিল্ড-করা ফাইলে sentinel env গোপন মান নেই (env ব্রাউজারে ইনলাইন হয় না)', () => {
  const leaks = [];
  for (const f of walk(BUILD_DIR)) {
    const text = fs.readFileSync(f, 'utf8');
    for (const v of SENTINEL_VALUES) if (text.includes(v)) leaks.push(path.relative(ROOT, f));
  }
  expect(leaks).toEqual([]);
});

test('কোনো বিল্ড-করা ফাইলে credential প্যাটার্ন নেই (key/token/hash/DB-ঠিকানা)', () => {
  const found = [];
  for (const f of walk(BUILD_DIR)) scanText(fs.readFileSync(f, 'utf8'), path.relative(ROOT, f), found);
  // scanText গোপন মান ছাপে না — শুধু কোথায় (where) ও কী ধরন (kind)
  const where = found.map((x) => `${x.where} [${x.kind}]`);
  expect(where).toEqual([]);
});

test('কোনো .map (সোর্স-ম্যাপ) ফাইল বিল্ড-আউটপুটে নেই', () => {
  const maps = walk(BUILD_DIR).filter((f) => f.endsWith('.map'));
  expect(maps).toEqual([]);
});
