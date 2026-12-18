// tests/render/sportsCategoryUx.test.js
// ---------------------------------------------------------------------------
// স্পোর্টস ক্যাটাগরি-ফার্স্ট UX রিগ্রেশন টেস্ট।
//
// নতুন UX: হোমপেজে কোনো ম্যাচ সরাসরি দেখানো হয় না। ইউজার প্রথমে খেলা বেছে নেয়
// (Football / Cricket), তারপর সেই খেলার Live ও Upcoming ম্যাচ দেখে।
//
// এখানে যা লক করা হচ্ছে:
//   • হোমপেজে লাইভ/আসন্ন ম্যাচের তালিকা রেন্ডার হয় না;
//   • হোমপেজ থেকে Football ও Cricket-এ যাওয়ার পথ আছে (ন্যাভিগেশন ভাঙেনি);
//   • Football পেজ শুধু football, Cricket পেজ শুধু cricket ফিল্টার করে;
//   • দুই পেজেই Live ও Upcoming — দুটো আলাদা সেকশন এবং খালি অবস্থা আছে;
//   • 'finished' ম্যাচ আর "আসন্ন" তালিকায় ঢোকে না;
//   • Popular Games ও বড় প্রোমোশনাল হিরো ব্যানার হোমপেজে নেই।
// ---------------------------------------------------------------------------

const { withScripts } = require('../helpers/viewScripts');

// matches.ejs-এর JSON কনফিগ ব্লক থেকে মান পড়া
function matchesConfig(html) {
  const m = /<script type="application\/json" id="matchesConfig">([\s\S]*?)<\/script>/.exec(html);
  if (!m) throw new Error('matchesConfig ব্লক পাওয়া যায়নি');
  return JSON.parse(m[1]);
}
const fs = require('fs');
const path = require('path');
const request = require('supertest');
// supertest-কে সরাসরি express অ্যাপ না দিয়ে helpers/app.js-এর শেয়ার্ড listening
// সার্ভার দেওয়া হচ্ছে — নাহলে supertest প্রতি রিকোয়েস্টে নিজে listen/close করে,
// যা সমান্তরাল রিকোয়েস্টে ECONNRESET তৈরি করত (helpers/app.js-এর ব্যাখ্যা দেখো)।
const { app } = require('../helpers/app');
const { pool } = require('../../db');
const { upsertMatch } = require('../../services/matchUpdater');

// docs/CSP.md ধাপ ৩: matches.ejs-এর কোড public/js/views/matches.js-এ
// সরানো হয়েছে, তাই টেমপ্লেট + তার স্ক্রিপ্ট একসাথে পড়া হয়।
const matchesView = require('../helpers/viewScripts')
  .readViewWithScripts('views', 'matches.ejs');

describe('হোমপেজ — ম্যাচ আর সরাসরি দেখানো হয় না', () => {
  let html;

  beforeAll(async () => {
    const res = await request(app).get('/');
    expect(res.status).toBe(200);
    html = res.text;
  });

  test('লাইভ ম্যাচের তালিকা হোমপেজে নেই', () => {
    expect(html).not.toContain('homeSportsRail');
    expect(html).not.toContain('id="homeSports"');
    expect(html).not.toContain("fetch('/matches/api/live'");
  });

  test('আসন্ন ম্যাচের কোনো সেকশন হোমপেজে নেই', () => {
    expect(html).not.toContain('id="upcomingList"');
    expect(html).not.toContain('id="liveList"');
  });

  test('Popular Games সেকশন সরানো হয়েছে', () => {
    expect(html).not.toContain('Popular Games');
    expect(html).not.toContain('popularGamesRow');
    expect(html).not.toContain('popular-games-scroll');
  });

  test('বড় প্রোমোশনাল হিরো ব্যানার সরানো হয়েছে', () => {
    expect(html).not.toContain('hero-section');
    expect(html).not.toContain('hero-heading');
    expect(html).not.toContain('hero-cta-row');
    expect(html).not.toContain('জন এখন অনলাইনে খেলছেন'); // হিরোর লাইভ-কাউন্ট ব্যাজ

    // দ্রষ্টব্য: <title> ও og:title-এ "…প্রেডিকশন ও ক্যাসিনো প্ল্যাটফর্ম" থেকে যায় —
    // সেটা সাইটের ব্র্যান্ডিং/SEO মেটাডেটা, হিরো ব্যানার নয়। তাই শুধু <body>-তে
    // ওই হেডলাইনটা আছে কি না দেখা হচ্ছে।
    const body = html.slice(html.indexOf('</head>'));
    expect(body).not.toContain('প্রেডিকশন ও ক্যাসিনো প্ল্যাটফর্ম');
  });

  test('গেম গ্রিড ও ক্যাটাগরি ট্যাব আগের মতোই আছে (গেম দুর্গম হয়ে যায়নি)', () => {
    // ক্যাটাগরি এখন একটাই সারি (.main-cat-nav: ক্যাসিনো/লাইভ ক্যাসিনো/স্পোর্টস…) ও "সব গেম" গ্রিড (#allGames)।
    expect(html).toContain('class="main-cat-nav"');
    expect(html).toContain('id="allGames"');
  });
});

describe('হোমপেজ থেকে খেলা নির্বাচন করা যায়', () => {
  test('স্পোর্টস মূল সারির একটা ট্যাব — Football/Cricket আলাদা টাইল নয় (Panda Sports-এর ভিতরে)', async () => {
    const res = await request(app).get('/');
    // স্পোর্টসে চাপ দিলে মাঝের পেজ ছাড়াই সরাসরি Panda Sports লবি
    expect(res.text).toContain('href="/games/launch/panda-sports/lobby"');
    expect(res.text).not.toContain('href="/games/launch/panda-sports/lobby?sport=football"');
  });

  test('বটম নেভে স্পোর্টস নেই (ওপরের মেনুতে আছে)', async () => {
    const res = await request(app).get('/');
    const nav = res.text.slice(res.text.indexOf('id="pubBottomNav"'));
    expect(nav.slice(0, nav.indexOf('</nav>'))).not.toContain('tab=sports');
  });
});

describe('Football ও Cricket পেজ', () => {
  test('Football পেজ শুধু football ফিল্টার করে', async () => {
    const res = await request(app).get('/matches/football');
    expect(res.status).toBe(200);
    // docs/CSP.md ধাপ ৩: স্পোর্ট মানটা এখন JSON কনফিগে যায়, স্ক্রিপ্টে নয়।
    expect(matchesConfig(res.text).sport).toBe('football');
    // ক্লায়েন্ট-সাইড ফিল্টার: বর্তমান স্পোর্টের তালিকাই (ALL_DATA[CURRENT_SPORT]) নেওয়া হয়
    expect(withScripts(res.text)).toMatch(/ALL_DATA\[CURRENT_SPORT\]/);
  });

  test('Cricket পেজ শুধু cricket ফিল্টার করে', async () => {
    const res = await request(app).get('/matches/cricket');
    expect(res.status).toBe(200);
    expect(matchesConfig(res.text).sport).toBe('cricket');
    expect(withScripts(res.text)).toMatch(/ALL_DATA\[CURRENT_SPORT\]/);
  });

  test('/sports/cricket-ও একই ফিল্টার নিয়ে রেন্ডার হয়', async () => {
    const res = await request(app).get('/sports/cricket');
    expect(res.status).toBe(200);
    expect(matchesConfig(res.text).sport).toBe('cricket');
  });

  test('দুই পেজেই Live ও Upcoming আলাদা সেকশন আছে', async () => {
    for (const url of ['/matches/football', '/matches/cricket']) {
      const res = await request(app).get(url);
      expect(res.text).toContain('id="liveSection"');
      expect(res.text).toContain('id="upcomingSection"');
      expect(res.text).toContain('id="liveList"');
      expect(res.text).toContain('id="upcomingList"');
    }
  });

  test('ম্যাচ না থাকলে খালি অবস্থা দেখানোর ব্যবস্থা আছে', async () => {
    const res = await request(app).get('/matches/football');
    expect(res.text).toContain('id="emptyState"');
  });

  test('ম্যাচ কার্ড থেকে বিদ্যমান ম্যাচ পেজে যাওয়া যায়', async () => {
    const res = await request(app).get('/matches/cricket');
    expect(withScripts(res.text)).toContain('/matches/${encodeURIComponent(m.id)}');
  });
});

describe('live / upcoming / finished শ্রেণিবিন্যাস', () => {
  test("'finished' ম্যাচ আসন্ন তালিকায় ঢোকে না", () => {
    // আগে শুধু 'live' খোঁজা হতো আর বাকি সব upcoming ধরা হতো — শেষ হওয়া ম্যাচও
    // "আসন্ন" হিসেবে দেখাত। এখন তিনটা স্ট্যাটাসই আলাদা করা হয়।
    expect(matchesView).toMatch(/status === 'finished'/);
    const renderFn = matchesView.slice(
      matchesView.indexOf('function renderMatches'),
      matchesView.indexOf('// Live section')
    );
    expect(renderFn).toContain("status === 'live'");
    expect(renderFn).toContain("status === 'finished'");
  });

  test('ডাটাবেজের স্ট্যাটাস মান তিনটাই — নতুন কনভেনশন তৈরি হয়নি', () => {
    const { VALID_STATUSES } = require('../../services/providers/normalizedMatch');
    expect(VALID_STATUSES).toEqual(['live', 'upcoming', 'finished']);
  });
});

describe('API ফিল্টারিং — আসল ডেটা দিয়ে', () => {
  const P = 'test-uxprovider';

  afterEach(async () => {
    await pool.query('DELETE FROM matches WHERE provider = $1', [P]);
  });

  test('/matches/api/live ফুটবল ও ক্রিকেট আলাদা করে ফেরত দেয়', async () => {
    await upsertMatch({
      provider: P, externalId: 'ux-fb', sport: 'football', title: 'Real vs Barca',
      teamA: 'Real', teamB: 'Barca', status: 'live', scoreA: '2', scoreB: '1',
      overs: null, league: 'La Liga', startTime: null, metadata: null
    });
    await upsertMatch({
      provider: P, externalId: 'ux-ck', sport: 'cricket', title: 'IND vs AUS',
      teamA: 'India', teamB: 'Australia', status: 'upcoming', scoreA: null, scoreB: null,
      overs: null, league: null, startTime: null, metadata: null
    });

    // /matches/api/live ফলাফল Redis-এ ১০ সেকেন্ড ক্যাশ করে (key `matches:live`), আর Redis পুরো স্যুটে শেয়ার্ড।
    // আগে চলা ফাইল এন্ডপয়েন্ট ছুঁয়ে গেলে বাসি (ম্যাচহীন) পেলোড ক্যাশে থাকে এবং এই টেস্টের সদ্য-ঢোকানো ম্যাচ দেখা
    // যায় না। ক্যাশ খালি করলে আসল ক্যোয়ারি চলে (assertion অপরিবর্তিত; staleSportsData.test.js-ও একই করে)।
    await require('../../services/cache').del('matches:live');
    const res = await request(app).get('/matches/api/live');
    expect(res.status).toBe(200);

    const fb = res.body.football.find((m) => m.teams.includes('Real'));
    const ck = res.body.cricket.find((m) => m.teams.includes('India'));

    expect(fb).toBeDefined();
    expect(ck).toBeDefined();
    // ক্রস-কন্টামিনেশন নেই — ফুটবল তালিকায় ক্রিকেট নেই এবং উল্টোটাও
    expect(res.body.football.some((m) => m.teams.includes('India'))).toBe(false);
    expect(res.body.cricket.some((m) => m.teams.includes('Real'))).toBe(false);

    expect(fb.status).toBe('live');
    expect(ck.status).toBe('upcoming');
  });
});
