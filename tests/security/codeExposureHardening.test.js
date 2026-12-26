// tests/security/codeExposureHardening.test.js
// ---------------------------------------------------------------------------
// সাইটের কোড/গঠন বাইরে থেকে জানা কঠিন করার সুরক্ষাগুলো:
//   ১. middleware/edgeFirewall.js — .env/.git/সোর্স/wp-admin/*.php/ট্র্যাভার্সাল
//      প্রোব 404, বারবার প্রোব করা IP সাময়িক ব্লক; আসল পেজ/অ্যাসেট কখনো ব্লক নয়।
//   ২. utils/stripHtmlComments.js — HTML থেকে ডেভ-কমেন্ট সরানো, স্ক্রিপ্ট/স্টাইল অক্ষত।
//   ৩. scripts/buildClientJs.js — ব্রাউজারের JS মিনিফাই + অবফাসকেট, কমেন্ট/সোর্স-ম্যাপ
//      নেই, আচরণ অপরিবর্তিত, প্রতিটা public JS ফাইল সফলভাবে বিল্ড হয়।
// ---------------------------------------------------------------------------

const express = require('express');
const request = require('supertest');
const vm = require('vm');
const fs = require('fs');
const path = require('path');
const { createEdgeFirewall, classifyProbe } = require('../../middleware/edgeFirewall');
const { stripHtmlComments } = require('../../utils/stripHtmlComments');
const { transformSource, listSources } = require('../../scripts/buildClientJs');
const { app: realApp } = require('../helpers/app');

const ROOT = path.join(__dirname, '..', '..');
const probe = (url) => classifyProbe({ originalUrl: url });

describe('ফায়ারওয়াল — প্রোব শনাক্তকরণ', () => {
  test.each([
    '/.env', '/.env.production', '/.git/config', '/.git/HEAD', '/.aws/credentials', '/.vscode/settings.json',
    '/package.json', '/package-lock.json', '/server.js', '/app.js', '/db.js', '/routes/payment.js',
    '/services/paymentMethods.js', '/middleware/auth.js', '/views/admin/login.ejs', '/node_modules/express/package.json',
    '/Dockerfile', '/render.yaml', '/wp-admin/', '/wp-login.php', '/xmlrpc.php', '/phpmyadmin/index.php',
    '/index.php', '/backup.sql', '/db.sqlite', '/site.zip', '/js/app.js.map', '/config.yml', '/server.key',
    '/../../etc/passwd', '/..%2f..%2fetc/passwd', '/%2e%2e/%2e%2e/etc/passwd', '/a%00.png', '/vendor/phpunit/x',
    '/actuator/env', '/cgi-bin/test.cgi'
  ])('%s প্রোব হিসেবে ধরা পড়ে', (url) => {
    expect(probe(url)).not.toBeNull();
  });

  test.each([
    '/', '/login', '/register', '/payment/deposit', '/payment/admin/payment-methods', '/admin', '/admin/users',
    '/admin/queues', '/admin/integrations', '/admin/logs', '/api/docs', '/api/ticker', '/js/views/index.js',
    '/js/ui-hooks.js', '/css/style.css', '/images/bkash.png', '/manifest.json', '/admin-manifest.json',
    '/robots.txt', '/sitemap.xml', '/service-worker.js', '/pwa.js', '/.well-known/assetlinks.json',
    '/uploads/docs/abc.png', '/profile?tab=security', '/games?q=a.b', '/matches/123', '/health',
    '/lang/en', '/help-center', '/wallet-callback/db-live'
  ])('%s স্বাভাবিক পাথ — ব্লক হয় না', (url) => {
    expect(probe(url)).toBeNull();
  });

  test('আসল অ্যাপে প্রোব সাধারণ 404 পায়, কোনো তথ্য ছাড়া', async () => {
    const app = realApp;
    for (const url of ['/.env', '/.git/config', '/package.json', '/routes/payment.js', '/wp-login.php']) {
      const res = await request(app).get(url);
      expect(res.status).toBe(404);
      expect(res.text).toBe('');
    }
    // স্বাভাবিক পেজ ও অ্যাসেট চলে
    expect((await request(app).get('/health')).status).toBe(200);
    expect((await request(app).get('/css/style.css')).status).toBe(200);
  });
});

describe('ফায়ারওয়াল — বারবার প্রোব করা IP সাময়িক ব্লক', () => {
  function miniApp(onBan) {
    const app = express();
    app.use(createEdgeFirewall({
      enabled: true, banEnabled: true, strikeLimit: 3, banSec: 60, onBan,
      prefix: `fwtest:${Date.now()}:${Math.random()}:`
    }));
    app.get('/', (req, res) => res.send('home'));
    app.get('/health', (req, res) => res.send('ok'));
    return app;
  }

  test('৩টা প্রোবের পর পুরো সাইট 403, কিন্তু /health খোলা; অ্যালার্ট একবারই', async () => {
    const onBan = jest.fn();
    const app = miniApp(onBan);
    expect((await request(app).get('/')).status).toBe(200);
    for (const u of ['/.env', '/.git/config', '/wp-login.php']) {
      expect((await request(app).get(u)).status).toBe(404);
    }
    expect((await request(app).get('/')).status).toBe(403);
    expect((await request(app).get('/health')).status).toBe(200);
    expect(onBan).toHaveBeenCalledTimes(1);
    expect(onBan.mock.calls[0][0]).toMatchObject({ reason: 'scanner_path', banSec: 60 });
  });

  test('প্রোব না করলে কখনো ব্লক হয় না', async () => {
    const onBan = jest.fn();
    const app = miniApp(onBan);
    for (let i = 0; i < 20; i++) expect((await request(app).get('/')).status).toBe(200);
    expect(onBan).not.toHaveBeenCalled();
  });

  test('FIREWALL বন্ধ থাকলে কিছুই আটকায় না', async () => {
    const app = express();
    app.use(createEdgeFirewall({ enabled: false }));
    app.get('/.env', (req, res) => res.send('x'));
    expect((await request(app).get('/.env')).status).toBe(200);
  });
});

describe('HTML ডেভ-কমেন্ট সরানো', () => {
  test('সাধারণ কমেন্ট মুছে যায়', () => {
    const html = '<div><!-- গোপন নোট: টাকার লজিক routes/payment.js --><p>hi</p><!--\nমাল্টি-লাইন\n--></div>';
    expect(stripHtmlComments(html)).toBe('<div><p>hi</p></div>');
  });

  test('script/style/textarea/pre-এর ভেতরের কিছু ছোঁয়া হয় না', () => {
    const html = '<script>var s = "<!-- not a comment -->";</script><style>/*x*/ a{} </style>' +
      '<textarea><!-- user text --></textarea><pre><!-- code --></pre>';
    expect(stripHtmlComments(html)).toBe(html);
  });

  test('কমেন্টের ভেতরে <script> থাকলেও পুরো কমেন্ট মুছে যায়', () => {
    expect(stripHtmlComments('<p>a</p><!-- <script src="/old.js"></script> --><p>b</p>'))
      .toBe('<p>a</p><p>b</p>');
  });

  test('IE কন্ডিশনাল কমেন্ট রাখা হয়', () => {
    const html = '<!--[if lt IE 9]><p>old</p><![endif]-->';
    expect(stripHtmlComments(html)).toBe(html);
  });

  test('app.js প্রোডাকশনে রেন্ডার করা HTML-এ এটা প্রয়োগ করে', () => {
    const src = fs.readFileSync(path.join(ROOT, 'app.js'), 'utf8');
    expect(src).toMatch(/if \(STRIP_HTML_COMMENTS\) out = stripHtmlComments\(out\)/);
    expect(src).toMatch(/STRIP_HTML_COMMENTS[\s\S]{0,120}process\.env\.NODE_ENV === 'production'/);
  });
});

describe('ক্লায়েন্ট JS মিনিফাই + অবফাসকেট', () => {
  const SAMPLE = `
    // গোপন ডেভ-নোট: ব্যালেন্স API /api/secret-balance
    /* ব্লক কমেন্ট */
    function computeBonusPreview(amount) {
      var depositBonusPercentage = 50;
      return { label: 'bonus-preview', value: amount * depositBonusPercentage / 100 };
    }
    globalThis.__result = computeBonusPreview(400);
  `;

  test('কমেন্ট, লোকাল নাম ও স্ট্রিং লুকানো হয়; আচরণ একই থাকে', async () => {
    const { code, mode } = await transformSource(SAMPLE, 'sample.js');
    expect(mode).toBe('obfuscated');
    expect(code).not.toMatch(/গোপন|ব্লক কমেন্ট|secret-balance/);
    expect(code).not.toContain('depositBonusPercentage');
    expect(code).not.toContain("'bonus-preview'");
    expect(code).not.toMatch(/sourceMappingURL/);

    const ctx = { globalThis: {} };
    ctx.globalThis = ctx;
    vm.runInNewContext(code, ctx);
    expect(ctx.__result).toEqual({ label: 'bonus-preview', value: 200 });
  });

  test('দুটো ফাইলের অবফাসকেটেড হেল্পার নাম আলাদা — একই পেজে সংঘর্ষ হয় না', async () => {
    const a = await transformSource('var x = "a"; globalThis.A = x;', 'js/a.js');
    const b = await transformSource('var y = "b"; globalThis.B = y;', 'js/b.js');
    const ctx = {};
    ctx.globalThis = ctx;
    vm.runInNewContext(a.code, ctx);
    vm.runInNewContext(b.code, ctx);
    expect([ctx.A, ctx.B]).toEqual(['a', 'b']);
  });

  test('ভুল সিনট্যাক্সের ফাইল কোনো কোড দেয় না (বিল্ড থামে: clientJsGate.test.js)', async () => {
    const r = await transformSource('function (', 'broken.js');
    expect(r.mode).toBe('skipped');
    expect(r.code).toBeNull();
  });

  test('প্রতিটা public JS ফাইল অবফাসকেট হয় এবং বৈধ JS থাকে', async () => {
    const files = listSources();
    expect(files.length).toBeGreaterThan(50);
    const failed = [];
    for (const f of files) {
      const rel = path.relative(path.join(ROOT, 'public'), f);
      const { code, mode } = await transformSource(fs.readFileSync(f, 'utf8'), rel);
      if (mode !== 'obfuscated') { failed.push(`${rel}: ${mode}`); continue; }
      expect(() => new vm.Script(code)).not.toThrow();
      expect(code).not.toMatch(/sourceMappingURL/);
    }
    expect(failed).toEqual([]);
  }, 120000);

  test('প্রোডাকশন বিল্ড ও সার্ভিং ঠিকমতো যুক্ত', () => {
    const pkg = require('../../package.json');
    expect(pkg.scripts.build).toMatch(/build:js/);
    expect(pkg.dependencies['javascript-obfuscator']).toBeDefined();
    expect(pkg.dependencies.terser).toBeDefined();
    const src = fs.readFileSync(path.join(ROOT, 'app.js'), 'utf8');
    const builtIdx = src.indexOf('express.static(BUILT_PUBLIC_DIR');
    const publicIdx = src.indexOf("express.static(path.join(__dirname, 'public')");
    expect(builtIdx).toBeGreaterThan(-1);
    expect(builtIdx).toBeLessThan(publicIdx); // বিল্ড করা কপি আগে
    const guardIdx = src.indexOf('app.use(rawJsGuard)');
    expect(guardIdx).toBeGreaterThan(builtIdx);
    expect(guardIdx).toBeLessThan(publicIdx); // সোর্সে ফেরত যাওয়া নেই
    const dockerfile = fs.readFileSync(path.join(ROOT, 'Dockerfile'), 'utf8');
    expect(dockerfile).toMatch(/RUN node scripts\/buildClientJs\.js/);
    expect(fs.readFileSync(path.join(ROOT, '.gitignore'), 'utf8')).toMatch(/^build$/m);
  });
});
