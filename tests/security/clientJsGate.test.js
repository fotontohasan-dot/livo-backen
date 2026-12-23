// প্রোডাকশনে ব্রাউজারের JS-এর সোর্স কখনো যায় না: বিল্ড ব্যর্থ হলে exit 1, বিল্ড কম থাকলে সার্ভার চালু হয় না, বাকি JS 404।
const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');
const express = require('express');
const request = require('supertest');
const gate = require('../../utils/clientJsGate');
const { leaks } = require('../../scripts/buildClientJs');

const ROOT = path.join(__dirname, '../..');
const PROD = { NODE_ENV: 'production' };

test('প্রোডাকশনে সবসময় বিল্ড করা কপি; env দিয়ে বন্ধ করা যায় না', () => {
  expect(gate.serveBuiltJs({ NODE_ENV: 'production', SERVE_BUILT_JS: 'false' })).toBe(true);
  expect(gate.serveBuiltJs({ NODE_ENV: 'development' })).toBe(false);
  expect(gate.serveBuiltJs({ NODE_ENV: 'development', SERVE_BUILT_JS: 'true' })).toBe(true);
});

describe('সার্ভার চালুর আগে', () => {
  let dir;
  beforeEach(() => { dir = fs.mkdtempSync(path.join(os.tmpdir(), 'cjs-')); });
  afterEach(() => fs.rmSync(dir, { recursive: true, force: true }));
  const opts = () => ({ builtDir: dir, builtSw: path.join(dir, 'sw.js'), sources: ['js/a.js', 'pwa.js'] });

  test('বিল্ড না থাকলে বা একটা ফাইল কম থাকলে থামে, সব থাকলে চলে', () => {
    expect(() => gate.assertClientBuild(PROD, opts())).toThrow(/npm run build/);
    fs.mkdirSync(path.join(dir, 'js'));
    for (const f of ['js/a.js', 'sw.js']) fs.writeFileSync(path.join(dir, f), '1');
    expect(() => gate.assertClientBuild(PROD, opts())).toThrow(/pwa\.js/);
    fs.writeFileSync(path.join(dir, 'pwa.js'), '1');
    expect(() => gate.assertClientBuild(PROD, opts())).not.toThrow();
  });
  test('প্রোডাকশনের বাইরে বিল্ড লাগে না', () => {
    expect(() => gate.assertClientBuild({ NODE_ENV: 'development' }, opts())).not.toThrow();
  });
  test('server.js DB ছোঁয়ার আগেই পরীক্ষা করে', () => {
    const src = fs.readFileSync(path.join(ROOT, 'server.js'), 'utf8');
    expect(src.indexOf('assertClientBuild()')).toBeGreaterThan(-1);
    expect(src.indexOf('assertClientBuild()')).toBeLessThan(src.indexOf('await connectDB()'));
  });
});

test('বিল্ডে নেই এমন JS ও সোর্স-ম্যাপ 404; ছবি, CSS ও JSON চলে', async () => {
  const app = express();
  app.use(gate.rawJsGuard);
  app.use(express.static(path.join(ROOT, 'public')));
  for (const u of ['/js/ui-hooks.js', '/pwa.js', '/js/ui-hooks.JS', '/js/%75i-hooks.js', '/js/../js/ui-hooks.js', '//js/ui-hooks.js', '/js/ui-hooks.js.map', '/js/ui-hooks.js?v=1', '/js/ui-hooks.js%20', '/js/ui-hooks.js.', '/js//ui-hooks.js']) {
    const res = await request(app).get(u);
    expect([u, res.status]).toEqual([u, 404]);
  }
  expect((await request(app).get('/manifest.json')).status).toBe(200);
  expect((await request(app).get('/css/style.css')).status).toBe(200);
  expect((await request(app).get('/js/%E0%A4%A.js')).status).toBe(400);
});

test('কোডে গোপন মান থাকলে ধরা পড়ে', () => {
  const env = { PAYMENT_API_KEY: ['v', 'alue', '1234567890'].join('') };
  expect(leaks(`var a="${env.PAYMENT_API_KEY}"`, 'js/a.js', env)).toEqual(['env PAYMENT_API_KEY']);
  expect(leaks('var a="hello"', 'js/a.js', env)).toEqual([]);
});

test('ভাঙা ফাইল থাকলে বিল্ড exit 1; ঠিক থাকলে সব ফাইল তৈরি, সোর্স-ম্যাপ ছাড়া', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'cjsb-'));
  try {
    for (const d of ['scripts', 'utils', 'public/js', 'assets']) fs.mkdirSync(path.join(dir, d), { recursive: true });
    for (const f of ['scripts/buildClientJs.js', 'scripts/scanSecrets.js', 'utils/clientJsGate.js', 'utils/vendorScripts.js', 'assets/service-worker.js']) fs.copyFileSync(path.join(ROOT, f), path.join(dir, f));
    fs.symlinkSync(fs.realpathSync(path.join(ROOT, 'node_modules')), path.join(dir, 'node_modules'));
    fs.writeFileSync(path.join(dir, 'public/js/good.js'), 'function hello(){ return "hi"; }');
    const run = () => spawnSync(process.execPath, ['scripts/buildClientJs.js'], { cwd: dir, encoding: 'utf8' });
    expect(run().status).toBe(0);
    expect(fs.existsSync(path.join(dir, 'build/public/js/good.js'))).toBe(true);
    expect(fs.existsSync(path.join(dir, 'build/assets/service-worker.js'))).toBe(true);

    fs.writeFileSync(path.join(dir, 'public/js/broken.js'), 'function (');
    const bad = run();
    expect(bad.status).toBe(1);
    expect(bad.stderr).toMatch(/js\/broken\.js/);
    expect(fs.existsSync(path.join(dir, 'build/public/js/broken.js'))).toBe(false);
  } finally { fs.rmSync(dir, { recursive: true, force: true }); }
}, 60000);

test('Render, Docker, npm start ও CI সব জায়গায় একই বিল্ড চলে', () => {
  const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8');
  const { scripts } = require('../../package.json');
  expect(scripts.prestart).toMatch(/&& node scripts\/buildClientJs\.js$/);
  expect(scripts.build).toMatch(/&& npm run build:js$/);
  expect(read('render.yaml')).toMatch(/buildCommand: npm ci && npm run build\s/);
  expect(read('.github/workflows/node.js.yml')).toMatch(/run: npm run build\n/);
});
