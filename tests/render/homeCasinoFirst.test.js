// tests/render/homeCasinoFirst.test.js
// ---------------------------------------------------------------------------
// ক্যাসিনো-প্রথম হোম: ন্যাভ ক্রম, সার্ভার-সাইড ফিল্টার (ক্যাটাগরি/প্রোভাইডার/A-Z/সার্চ),
// খালি ক্যাটাগরি লুকানো, ম্যাচ সাইডবারের সর্বোচ্চ সীমা, সাসপেন্ড আচরণ ও গেম-লঞ্চ লিংক।
// ওয়ালেট/সেটেলমেন্ট/ডিপোজিট লজিক এখানে ছোঁয়া হয়নি — শুধু ভিউ ও হোমের ডেটা-পড়া।
// ---------------------------------------------------------------------------

const request = require('supertest');
const { app, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const cache = require('../../services/cache');
const autoSuspend = require('../../services/autoSuspend');

jest.setTimeout(60000);

const P = 'HcTestProv';
const P_DOWN = 'HcTestDown';
const CAT_ACTIVE = 'hctest_slots';
const CAT_EMPTY = 'hctest_empty';

const SEED = [
  // [name, slug, category, provider, gameId, active, adminDisabled]
  ['Alpha Fortune', 'hc-alpha', CAT_ACTIVE, P, 'hc-1', true, false],
  ['Apple Spin', 'hc-apple', CAT_ACTIVE, P, 'hc-2', true, false],
  ['Beta Crash', 'hc-beta', CAT_ACTIVE, P, 'hc-3', true, false],
  ['বাংলা গেম', 'hc-bangla', CAT_ACTIVE, P, 'hc-4', true, false],
  ['Down Game', 'hc-down', CAT_ACTIVE, P_DOWN, 'hc-5', true, false],
  ['Hidden Inactive', 'hc-inactive', CAT_EMPTY, P, 'hc-6', false, false],
  ['Hidden Disabled', 'hc-disabled', CAT_EMPTY, P, 'hc-7', true, true]
];

async function clearCache() {
  await cache.del('home:casino:facets', 'home:casino:rows', 'home:casino:banners', 'home:casino:brands', 'home:casino:providerRows');
}

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const r = await pool.query('SELECT id FROM users WHERE username=$1', [username]);
  return { agent, id: r.rows[0].id };
}

beforeAll(async () => {
  for (const [name, slug, category, provider, gid, active, disabled] of SEED) {
    await pool.query(
      `INSERT INTO games (name, slug, emoji, category, provider, provider_game_id, is_active, admin_disabled)
       VALUES ($1, $2, '🎰', $3, $4, $5, $6, $7)
       ON CONFLICT (slug) DO UPDATE SET is_active = EXCLUDED.is_active, admin_disabled = EXCLUDED.admin_disabled,
         category = EXCLUDED.category, provider = EXCLUDED.provider, provider_game_id = EXCLUDED.provider_game_id`,
      [name, slug, category, provider, gid, active, disabled]
    );
  }
  await clearCache();
});

afterAll(async () => {
  await pool.query(`DELETE FROM games WHERE slug LIKE 'hc-%'`);
  await clearCache();
});

afterEach(() => jest.restoreAllMocks());

describe('হোম — 200 ও নেভিগেশন ক্রম', () => {
  test('লগইন ছাড়া হোম 200', async () => {
    const res = await request(app).get('/');
    expect(res.status).toBe(200);
    expect(res.text).toContain('id="casinoHome"');
  });

  test('লগইন করা অবস্থায় হোম 200', async () => {
    const u = await makeUser();
    const res = await u.agent.get('/');
    expect(res.status).toBe(200);
    expect(res.text).toContain('id="casinoHome"');
    await pool.query('DELETE FROM users WHERE id = $1', [u.id]).catch(() => {});
  });

  test('ক্যাসিনো সাসপেন্ড থাকলেও হোম 200 ও "সাময়িকভাবে বন্ধ" দেখায়', async () => {
    jest.spyOn(autoSuspend, 'suspendedCasinoProviders').mockResolvedValue(new Set([P_DOWN]));
    const res = await request(app).get(`/?provider=${P_DOWN}`);
    expect(res.status).toBe(200);
    expect(res.text).toContain('cs-suspended');
    expect(res.text).toContain('সাময়িকভাবে বন্ধ');
    expect(res.text).not.toContain('/games/launch/HcTestDown/hc-5'); // সাসপেন্ড কার্ডে লঞ্চ-লিংক নেই
  });

  test('সাসপেন্ড-অবস্থা পড়া ব্যর্থ হলে ফেইল-ওপেন (হোম ভাঙে না)', async () => {
    jest.spyOn(autoSuspend, 'suspendedCasinoProviders').mockRejectedValue(new Error('boom'));
    const res = await request(app).get(`/?provider=${P}`);
    expect(res.status).toBe(200);
  });

  const navLabels = (html) => [...html.matchAll(/<a href="[^"]+" class="main-cat-item[^"]*"[^>]*>.*?<span>([^<]+)<\/span><\/a>/g)].map((m) => m[1]);
  const navLinks = (html) => [...html.matchAll(/<a href="([^"]+)" class="main-cat-item/g)].map((m) => m[1]);

  test('ন্যাভ: একটাই সারি, মালিকের ক্রমে — গরম, স্লট, লাইভ, পোকার, স্পোর্টস, ফিশিং, লটারি, ই-স্পোর্টস (শেষে)', async () => {
    const res = await request(app).get('/');
    expect(navLabels(res.text)).toEqual(['গরম', 'স্লট', 'লাইভ', 'পোকার', 'স্পোর্টস', 'ফিশিং', 'লটারি', 'ই-স্পোর্টস']);
    expect(navLinks(res.text)).toEqual(['/?tab=hot#allGames', '/?tab=slots#allGames', '/?tab=live#allGames', '/?tab=poker#allGames', '/?tab=sports#allGames', '/?tab=fishing#allGames', '/?tab=lottery#allGames', '/?tab=esports#allGames']);
    // ক্রিকেট/ফুটবল আলাদা টাইল নেই — স্পোর্টসের ভিতরে
    expect(res.text).not.toContain('/games/launch/panda-sports/lobby?sport=');
  });

  test('English locale-এ নতুন লেবেল ইংরেজিতে আসে', async () => {
    const { agent } = await getCsrfAgent('/register');
    await agent.get('/lang/en').set('Referer', '/');
    const res = await agent.get('/');
    expect(res.status).toBe(200);
    expect(res.text).toMatch(/<html lang="en"/);
    for (const label of ['Sports', 'Fishing', 'Lottery', 'All games']) {
      expect(res.text).toContain(label);
    }
    expect(navLabels(res.text)[0]).toBe('Hot');
  });
});

describe('গেম ফিল্টার (সার্ভার-সাইড)', () => {
  const names = (html) => [...html.matchAll(/<div class="cs-name">([^<]*)<\/div>/g)].map((m) => m[1]);
  const gridPart = (html) => html.slice(html.indexOf('id="allGames"'));

  test('A অক্ষর শুধু A-দিয়ে-শুরু গেম ফেরায়', async () => {
    const res = await request(app).get(`/?provider=${P}&letter=A`);
    const got = names(gridPart(res.text));
    expect(got).toEqual(['Alpha Fortune', 'Apple Spin']);
  });

  test('অক্ষর ছোট হাতের হলেও কাজ করে; অবৈধ অক্ষর উপেক্ষিত (ফিল্টার নেই)', async () => {
    const lower = await request(app).get(`/?provider=${P}&letter=b`);
    expect(names(gridPart(lower.text))).toEqual(['Beta Crash']);
    const junk = await request(app).get(`/?provider=${P}&letter=%E0%A6%AC`); // বাংলা অক্ষর
    expect(junk.status).toBe(200);
    expect(names(gridPart(junk.text))).toEqual(expect.arrayContaining(['Alpha Fortune', 'বাংলা গেম']));
  });

  test('সার্চ ঠিক গেম ফেরায় (ILIKE, % _ লিটারেল)', async () => {
    const res = await request(app).get(`/?provider=${P}&q=spin`);
    expect(names(gridPart(res.text))).toEqual(['Apple Spin']);
    const wild = await request(app).get(`/?provider=${P}&q=%25`);
    expect(names(gridPart(wild.text))).toEqual([]); // % ওয়াইল্ডকার্ড নয়
  });

  test('সব গেম A-Z ক্রমে (ইংরেজি নাম আগে নামের ক্রমে)', async () => {
    const res = await request(app).get(`/?provider=${P}`);
    const got = names(gridPart(res.text)).filter((n) => /^[A-Za-z]/.test(n));
    expect(got).toEqual(['Alpha Fortune', 'Apple Spin', 'Beta Crash']);
  });

  test('প্রোভাইডার ও ক্যাটাগরি ফিল্টার', async () => {
    const byProv = await request(app).get(`/?provider=${P_DOWN}`);
    expect(names(gridPart(byProv.text))).toEqual(['Down Game']);
    const byCat = await request(app).get(`/?category=${CAT_ACTIVE}&provider=${P}&letter=B`);
    expect(names(gridPart(byCat.text))).toEqual(['Beta Crash']);
  });

  test('ফিল্টার সক্রিয় থাকলে খালি ফলে "কোনো গেম নেই" বার্তা', async () => {
    const res = await request(app).get(`/?provider=${P}&q=zzzzzz-nothing`);
    expect(res.status).toBe(200);
    expect(res.text).toContain('cs-empty');
  });

  test('inactive ও admin_disabled গেম কখনো দেখায় না', async () => {
    const res = await request(app).get(`/?provider=${P}`);
    const got = names(gridPart(res.text));
    expect(got).not.toContain('Hidden Inactive');
    expect(got).not.toContain('Hidden Disabled');
  });

  test('প্রোভাইডারের নাম কোথাও দেখায় না; ক্যাটাগরি/প্রোভাইডার চিপ আর A-Z সারি নেই', async () => {
    const res = await request(app).get('/');
    const body = res.text.slice(res.text.indexOf('id="casinoHome"'));
    expect(body).not.toContain('class="cs-cats"');
    expect(body).not.toContain('class="cs-az"');
    expect(body).not.toContain('class="cs-prov"');
    expect(body).not.toContain(`>${P}<`);
    expect(body).not.toContain(`— ${P}`);
  });

  test('পেজিনেশন আইডেম্পোটেন্ট: একই URL দুইবার = একই ফল; অবৈধ page = ১', async () => {
    const a = await request(app).get(`/?provider=${P}&page=1`);
    const b = await request(app).get(`/?provider=${P}&page=1`);
    expect(names(gridPart(a.text))).toEqual(names(gridPart(b.text)));
    const bad = await request(app).get(`/?provider=${P}&page=-5`);
    expect(names(gridPart(bad.text))).toEqual(names(gridPart(a.text)));
  });

  test('ফিল্টার সক্রিয় থাকলে ক্যাটাগরি-সারি লুকানো', async () => {
    const res = await request(app).get(`/?provider=${P}`);
    const body = res.text.slice(res.text.indexOf('id="casinoHome"'));
    expect(body).not.toContain('class="cs-h-scroll"');
    const all = await request(app).get('/');
    // আনফিল্টার্ড হোমে "সব গেম"-এর পেজিনেশন নেই — শুধু গরম গ্রিড
    expect(all.text.slice(all.text.indexOf('id="casinoHome"'))).not.toContain('class="cs-pager"');
  });
});

describe('গেম লঞ্চ ও আচরণ অপরিবর্তিত', () => {
  test('কার্ডের লিংক লবির লঞ্চ-পথের মতোই /games/launch/:provider/:id', async () => {
    const res = await request(app).get(`/?provider=${P}&letter=A`);
    expect(res.text).toContain('href="/games/launch/HcTestProv/hc-1"');
    expect(res.text).toContain('href="/games/launch/HcTestProv/hc-2"');
  });

  test('লঞ্চ রুট আগের মতোই সাড়া দেয় (অতিথির জন্য রিডাইরেক্ট/অস্বীকার, 404/500 নয়)', async () => {
    const r = await request(app).get('/games/launch/HcTestProv/hc-1');
    expect([301, 302, 303, 307, 401, 403]).toContain(r.status);
  });

  test('লবি /games আগের মতোই 200/302 এবং পুরনো বটম-বার অপরিবর্তিত', async () => {
    const r = await request(app).get('/games');
    expect([200, 302]).toContain(r.status);
    if (r.status === 200) {
      expect(r.text).toContain('<span>আমন্ত্রণ</span>');
      expect(r.text).not.toContain('<span>ওয়ালেট</span>');
    }
  });

  test('হোমের বটম-বার (হোম, আমন্ত্রণ, প্রমোশন, সেবা, প্রোফাইল) — সব লিংক আসল রুটে যায়', async () => {
    const res = await request(app).get('/');
    const nav = res.text.slice(res.text.indexOf('id="pubBottomNav"'));
    const hrefs = [...nav.matchAll(/<a href="([^"]+)" class="pub-nav-item/g)].map((m) => m[1]);
    expect(hrefs).toEqual(['/', '/extra/invitation', '/promotions', '/chat', '/profile']);
    for (const href of hrefs) {
      const r = await request(app).get(href);
      expect([200, 302]).toContain(r.status);
    }
  });
});

describe('হোম পেজ — লাইভ ম্যাচ বক্স নেই, হোম-অনলি ব্লক', () => {
  test('হোমে লাইভ ম্যাচ (ইন-প্লে) বক্স রেন্ডার হয় না', async () => {
    const res = await request(app).get('/');
    expect(res.text).not.toContain('id="homeHub"');
    expect(res.text).not.toContain('class="cs-matches"');
    expect(res.text).not.toContain('home-matches.js');
  });

  test('আসল হোমে ডিপোজিট শর্টকাট, রিসেন্ট উইনস, মেগা জ্যাকপট ও লাইসেন্স লোগো আছে', async () => {
    const res = await request(app).get('/');
    expect(res.text).toContain('class="shortcut-bar"');
    expect(res.text).toContain('class="recent-wins"');
    expect(res.text).toContain('class="mega-jackpot"');
    expect(res.text).toContain('class="footer-badge');
  });

  test.each([`/?provider=${P}`, '/?tab=slots', '/?tab=live', `/?category=${CAT_ACTIVE}`])(
    'ফিল্টার/ট্যাব/প্রোভাইডার পেজে (%s) এগুলো নেই',
    async (href) => {
      const res = await request(app).get(href);
      expect(res.status).toBe(200);
      expect(res.text).not.toContain('class="shortcut-bar"');
      expect(res.text).not.toContain('class="recent-wins"');
      expect(res.text).not.toContain('class="mega-jackpot"');
      expect(res.text).not.toContain('class="footer-badge');
    }
  );

  // মালিকের নির্দেশ (১৮ ডিসেম্বর): সারির শিরোনামে প্রোভাইডারের নাম নয় — লাইভ ক্যাসিনো, স্লট, সব গেম (A-Z)
  test('হোমের ওপরে লাইভ ক্যাসিনো, স্লট, সব গেম (A-Z) — প্রতিটার নিজস্ব সারি, প্রোভাইডারের নাম নেই', async () => {
    const seed = [
      ['HcRow Live', 'hc-row-live', 'live', 'db-live', 'type-9001'],
      ['HcRow Slot', 'hc-row-slot', 'slots', 'db-slots', '9002'],
      ['HcRow Scorpio', 'hc-row-scorpio', 'slots', 'scorpio', '9003']
    ];
    for (const [name, slug, category, provider, gid] of seed) {
      await pool.query(
        `INSERT INTO games (name, slug, emoji, category, provider, provider_game_id, is_active, admin_disabled)
         VALUES ($1, $2, '🎰', $3, $4, $5, true, false)
         ON CONFLICT (slug) DO UPDATE SET is_active = true, admin_disabled = false,
           provider = EXCLUDED.provider, provider_game_id = EXCLUDED.provider_game_id`,
        [name, slug, category, provider, gid]
      );
    }
    await clearCache();
    try {
      const res = await request(app).get('/');
      const html = res.text;
      expect(html).not.toMatch(/>(DB Live|DB Slots|Scorpio)<\/span>/);
      const live = html.indexOf('>লাইভ ক্যাসিনো</span>');
      const slots = html.indexOf('>স্লট</span>', live);
      const scorpio = html.indexOf('>সব গেম (A-Z)</span>');
      expect(live).toBeGreaterThan(-1);
      expect(slots).toBeGreaterThan(live);
      expect(scorpio).toBeGreaterThan(slots);
      expect(html).toContain('/?provider=db-live#allGames');
    } finally {
      await pool.query(`DELETE FROM games WHERE slug = ANY($1::text[])`, [seed.map((x) => x[1])]);
      await clearCache();
    }
  });
});


describe('সব গেম (A-Z) পেজ', () => {
  // ধরন-চিপ (সব / hc_cat_other / স্লট) সরানো হয়েছে — ওপরের ট্যাবেই ধরন বাছাই হয়
  test('ধরন-চিপের সারি নেই, কাঁচা hc_cat_* কী দেখায় না', async () => {
    const seed = [['AZ Other', 'az-other-1', 'other', 'scorpio', '9101'], ['AZ Slot', 'az-slot-1', 'slots', 'scorpio', '9102']];
    for (const [name, slug, category, provider, gid] of seed) {
      await pool.query(
        `INSERT INTO games (name, slug, emoji, category, provider, provider_game_id, is_active, admin_disabled)
         VALUES ($1, $2, '🎰', $3, $4, $5, true, false)
         ON CONFLICT (slug) DO UPDATE SET is_active = true, admin_disabled = false, category = EXCLUDED.category`,
        [name, slug, category, provider, gid]
      );
    }
    await clearCache();
    try {
      const res = await request(app).get('/?provider=scorpio');
      expect(res.status).toBe(200);
      expect(res.text).not.toContain('hc_cat_');
      expect(res.text).not.toMatch(/[?&]category=(other|slots)/);
    } finally {
      await pool.query(`DELETE FROM games WHERE slug = ANY($1::text[])`, [seed.map((x) => x[1])]);
      await clearCache();
    }
  });
});

describe('ট্যাব ও প্রোভাইডার সারি', () => {
  const names = (html) => [...html.matchAll(/<div class="cs-name">([^<]*)<\/div>/g)].map((m) => m[1]);
  const gridPart = (html) => html.slice(html.indexOf('id="allGames"'));
  const TAB_SEED = [
    // [name, slug, category, provider, gameId, sub_category]
    ['Tab Panda Sports', 'hct-panda', 'sports', 'panda-sports', 'lobby-hct', null],
    ['Tab eSports', 'hct-esports', 'esports', 'db-esports', 'lobby-hct', null],
    ['Tab Royal Fishing', 'hct-fish', 'slots', 'scorpio', '5:hct-fish', 'JiLi'],
    ['Tab Teen Patti', 'hct-teen', 'other', 'scorpio', '5:hct-teen', 'JiLi'],
    ['Tab Keno Draw', 'hct-keno', 'other', 'scorpio', '1:hct-keno', 'Pragmatic Play'],
    ['Tab Lucky Slot', 'hct-slot', 'slots', 'scorpio', '3:hct-slot', 'PGSoft'],
    ['Tab Live Wheel', 'hct-live', 'live', 'scorpio', '1:hct-live', 'Pragmatic Play']
  ];

  beforeAll(async () => {
    for (const [name, slug, category, provider, gid, sub] of TAB_SEED) {
      await pool.query(
        `INSERT INTO games (name, slug, emoji, category, sub_category, provider, provider_game_id, is_active, admin_disabled)
         VALUES ($1, $2, '🎰', $3, $4, $5, $6, true, false)
         ON CONFLICT (slug) DO UPDATE SET category = EXCLUDED.category, sub_category = EXCLUDED.sub_category, is_active = true`,
        [name, slug, category, sub, provider, gid]
      );
    }
    await clearCache();
  });
  afterAll(async () => {
    await pool.query(`DELETE FROM games WHERE slug LIKE 'hct-%'`);
    await clearCache();
  });

  test('ই-স্পোর্টস ট্যাবে শুধু DB eSports, স্পোর্টস ট্যাবে শুধু Panda Sports', async () => {
    const lobby = (html) => [...gridPart(html).matchAll(/class="lb lb--(\w+)" href="([^"]+)" aria-label="([^"]+)"/g)].map((m) => m[3]); // একটাই লবি: পুরো-চওড়া ব্যানার
    const es = lobby((await request(app).get('/?tab=esports')).text);
    expect(es).toContain('Tab eSports');
    expect(es).not.toContain('Tab Panda Sports');
    expect(es).not.toContain('Tab Lucky Slot');
    const res = await request(app).get('/?tab=sports');
    const got = lobby(res.text);
    expect(got).toContain('Tab Panda Sports');
    expect(got).not.toContain('Tab eSports');
    expect(got).not.toContain('Tab Lucky Slot');
    expect(gridPart(res.text)).not.toContain('class="cs-brands"');
  });

  test('ক্যাটাগরি, প্রোভাইডার ও সার্চের ভেতরে ফুটার নেই, মূল হোমে আছে', async () => {
    for (const u of ['/?tab=hot', '/?tab=slots', '/?tab=live', '/?tab=poker', '/?tab=sports', '/?tab=fishing', '/?tab=lottery', '/?tab=esports', '/?q=Tab']) {
      expect((await request(app).get(u)).text).not.toMatch(/<footer/);
    }
    expect((await request(app).get('/')).text).toMatch(/<footer/);
  });

  test('Panda/eSports অন্য কোথাও দেখায় না (হোম, গরম, স্লট, সার্চ)', async () => {
    for (const u of ['/', '/?tab=hot', '/?tab=slots', '/?q=Tab']) {
      const res = await request(app).get(u);
      const body = res.text.slice(res.text.indexOf('id="casinoHome"'));
      expect(body).not.toContain('Tab Panda Sports');
      expect(body).not.toContain('Tab eSports');
    }
  });

  test('প্রতিটা গেম ঠিক ট্যাবে: ফিশিং, পোকার, লটারি, লাইভ, স্লট', async () => {
    const tab = async (k) => names(gridPart((await request(app).get(`/?tab=${k}`)).text)).filter((n) => n.startsWith('Tab '));
    expect(await tab('fishing')).toEqual(['Tab Royal Fishing']);
    expect(await tab('poker')).toEqual(['Tab Teen Patti']);
    expect(await tab('lottery')).toEqual(['Tab Keno Draw']);
    expect(await tab('live')).toEqual(['Tab Live Wheel']);
    expect(await tab('slots')).toEqual(['Tab Lucky Slot']);
  });

  test('ট্যাবে প্রোভাইডার সারি (লোগো বা নাম); প্রোভাইডার চাপলে শুধু তার গেম', async () => {
    const res = await request(app).get('/?tab=poker');
    const part = gridPart(res.text);
    expect(part).toContain('class="cs-brands"');
    expect(part).toContain('src="/images/providers/jili.jpg"');
    const live = gridPart((await request(app).get('/?tab=live&brand=Pragmatic%20Play')).text);
    expect(names(live).filter((n) => n.startsWith('Tab '))).toEqual(['Tab Live Wheel']);
    expect(live).toMatch(/class="cs-brand active"[^>]*aria-current="true"/);
  });

  test('অজানা ট্যাব উপেক্ষিত', async () => {
    const res = await request(app).get('/?tab=nope');
    expect(res.status).toBe(200);
    expect(res.text).not.toContain('class="cs-brands"');
  });
});
