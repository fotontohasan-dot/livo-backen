// নিরাপত্তা-সংবেদনশীল কোড কেবল CSPRNG থেকে, modulo ছাড়া; আর NODE_ENV ভুল/ফাঁকা হলে প্রোডাকশন আচরণ।
const fs = require('fs');
const path = require('path');
const { randomString } = require('../../utils/secureRandom');
const { normalizeNodeEnv } = require('../../utils/envMode');
const ROOT = path.join(__dirname, '../..');
const walk = (d) => fs.readdirSync(path.join(ROOT, d), { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(`${d}/${e.name}`) : e.name.endsWith('.js') ? [`${d}/${e.name}`] : []));
const files = ['app.js', 'server.js', 'worker.js', 'migrations.js', 'db.js', ...['routes', 'services', 'middleware', 'utils'].flatMap(walk)];
const code = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8').split('\n').filter((l) => !/^\s*(\/\/|\*)/.test(l)).join('\n');

test('Math.random শুধু লগ-স্যাম্পল, রিট্রাই-বিলম্ব ও পরিষ্কারের পালায়', () => {
  expect(files.filter((f) => /Math\.random/.test(code(f))).sort()).toEqual(['middleware/apiLogger.js', 'services/cache.js', 'services/liveCasinoService.js', 'services/refreshTokens.js']);
});
test('র‍্যান্ডম বাইটের modulo দিয়ে কোনো কোড বানানো হয় না; ডাটাবেজের random() দিয়েও নয়', () => {
  expect(files.filter((f) => /\b(b|bytes|buf)\[[^\]]+\]\s*%/.test(code(f)))).toEqual([]);
  expect(code('migrations.js')).not.toMatch(/md5\(random\(\)/);
});
test('randomString: শুধু দেওয়া বর্ণমালা, সমান সম্ভাবনা', () => {
  const A = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'; // ৩১ অক্ষর — modulo হলে প্রথম ৮টা বেশি আসত
  const n = 124000; const s = randomString(A, n); const c = {};
  for (const ch of s) c[ch] = (c[ch] || 0) + 1;
  expect(Object.keys(c).sort().join('')).toBe([...A].sort().join(''));
  const chi = [...A].reduce((t, ch) => t + (c[ch] - n / 31) ** 2 / (n / 31), 0);
  expect(chi).toBeLessThan(80); // ৩০ df, p < 1e-5; modulo-তে ~৩৬০
  for (const bad of [['', 5], ['A', 5], ['AB', 0], ['AB', 1.5]]) expect(() => randomString(...bad)).toThrow(RangeError);
});
test.each([[undefined, 'production', undefined], ['prod', 'production', undefined], ['Production', 'production', undefined], ['staging', 'production', 'staging'], ['test', 'test', undefined], ['development', 'development', undefined]])('NODE_ENV=%s → %s', (v, out, app) => {
  const env = v === undefined ? {} : { NODE_ENV: v };
  normalizeNodeEnv(env);
  expect([env.NODE_ENV, env.APP_ENV]).toEqual([out, app]);
});
test('ডিফল্ট অ্যাকাউন্ট বা পাসওয়ার্ড কোডে নেই', () => {
  for (const f of files) {
    expect([f, /bcrypt\.hash(Sync)?\(\s*['"`](?!dummy-)/.test(code(f))]).toEqual([f, false]);
    expect([f, /(SECRET|_KEY|PASSWORD|TOKEN)\s*(\|\||\?\?)\s*['"][^'"]+['"]/.test(code(f))]).toEqual([f, false]);
  }
});
