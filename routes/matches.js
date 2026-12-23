const express = require('express');
const { requireIntParam } = require('../middleware/validate');
const router = express.Router();

// Matches that must not accept new bets (feed statuses are lower-cased; admin-created rows may be capitalised).
const BETTING_CLOSED_MATCH_STATUSES = new Set(['finished', 'completed', 'cancelled', 'canceled', 'abandoned']);

const { pool } = require('../db');
const { assessMatchFreshness, annotateStale } = require('../services/dataFreshness');
const autoSuspend = require('../services/autoSuspend');
const { isAuth } = require('../middleware/auth');
const { requireFeature } = require('../middleware/featureGate');
const { createLimiter } = require('../middleware/rateLimitFactory');
const { userOrIpKey } = require('../middleware/rateLimitPolicy');
// পুরো রাউটারে `sports` গেট — ম্যাচ ব্রাউজিং স্পোর্টস সেকশনেরই অংশ।
// বেটিং আলাদাভাবে `sports_betting` দিয়ে গেটেড (নিচে POST /:id/bet), যাতে
// "ম্যাচ দেখা যাবে কিন্তু বাজি ধরা যাবে না" অবস্থাটাও সম্ভব হয়।
router.use(requireFeature('sports'));
const { getSetting } = require('../services/settings');
const { dailyBetLimitHit } = require('../services/betLimits');
const { resolveOdd, resolveLayOdd, isRunnerSuspended } = require('../services/oddsResolver');
const { normalizeBetType, calcRisk, calcLiability, calcPotentialPayout, settlementCredit } = require('../services/layBet');
const { broadcastDemoStats } = require('../services/socket');
const { emitMyBetsChanged } = require('../services/notify');
const cache = require('../services/cache');
const { ensureDefaultMarkets } = require('../services/autoMarkets');
const { buildMarketView, filterMarketView, runnersFor } = require('../services/marketLayout');
const { liveForClient } = require('../services/liveData');

function formatMatch(row) {
  return {
    id: row.id,
    sport: row.sport,
    league: row.league || null,
    name: row.title || null,
    teams: [row.team_a || 'Team A', row.team_b || 'Team B'],
    homeTeam: row.team_a || 'Team A',
    awayTeam: row.team_b || 'Team B',
    homeScore: row.score_a != null ? row.score_a : null,
    awayScore: row.score_b != null ? row.score_b : null,
    overs: row.overs || null,
    status: row.status || 'upcoming',
    date: row.start_time || null,
    logoA: row.logo_a || null,
    logoB: row.logo_b || null,
    // A1: বাসি-পতাকা — যেখানেই ম্যাচ দেখানো হয় সেখানে এটা দেখাতে হবে (data_stale, synced_at)
    ...annotateStale(row)
  };
}

router.get('/', (req, res) => {
  res.render('matches', {
    currentPage: 'matches',
    sport: 'all',
    title: req.t('matches_upcoming_title'),
    user: req.session ? req.session.user : null
  });
});

router.get('/worldcup', (req, res) => {
  res.render('matches', {
    currentPage: 'worldcup',
    sport: 'cricket',
    title: 'World Cup',
    user: req.session ? req.session.user : null
  });
});

router.get('/cricket', (req, res) => {
  res.render('matches', {
    currentPage: 'cricket',
    sport: 'cricket',
    title: 'Cricket',
    user: req.session ? req.session.user : null
  });
});

router.get('/tennis', (req, res) => {
  res.render('matches', {
    currentPage: 'tennis',
    sport: 'tennis',
    title: 'Tennis',
    user: req.session ? req.session.user : null
  });
});

router.get('/football', (req, res) => {
  res.render('matches', {
    currentPage: 'football',
    sport: 'football',
    title: 'Football',
    user: req.session ? req.session.user : null
  });
});

router.get('/api/live', async (req, res) => {
  try {
    const CACHE_KEY = 'matches:live';
    const cached = await cache.get(CACHE_KEY);
    if (cached) return res.json(cached);

    // দ্রষ্টব্য: এখানে আগে `result, home_odds, draw_odds, away_odds` কলামগুলোও SELECT করা
    // হতো, কিন্তু matches টেবিলে ওই কলামগুলো কখনো তৈরিই হয়নি। ফলে কোয়েরিটা প্রতিবার
    // "column \"result\" does not exist" এরর দিত, নিচের catch ব্লক সেটা গিলে ফেলে
    // `{ success: true, cricket: [], football: [] }` ফেরত দিত — অর্থাৎ ম্যাচ পেজে
    // কখনোই কোনো ম্যাচ দেখাত না, অথচ HTTP 200 আসায় সমস্যাটা ধরা পড়ত না।
    // formatMatch() ওই চারটা কলামের একটাও ব্যবহার করে না, তাই SELECT থেকে বাদ দেওয়াই
    // সবচেয়ে ছোট নিরাপদ ফিক্স — কোনো আউটপুট ফিল্ড হারায় না।
    const result = await pool.query(
      // প্রতি স্পোর্টের জন্য আলাদা সীমা।
      //
      // আগে একটাই `LIMIT 100` ছিল গোটা তালিকায়। ফলে এক স্পোর্টে ১০০-র বেশি
      // ম্যাচ থাকলে অন্য স্পোর্টটা রেসপন্স থেকে সম্পূর্ণ বাদ পড়ে যেত —
      // ফুটবলের ভরা দিনে ক্রিকেট ট্যাব খালি দেখাত। row_number() দিয়ে
      // প্রতিটা স্পোর্ট নিজের কোটা পায়, তাই একটা অন্যটাকে চাপা দিতে পারে না।
      `SELECT id, title, team_a, team_b, sport, league, status, start_time,
              score_a, score_b, overs, logo_a, logo_b, provider, synced_at
       FROM (
         SELECT *, row_number() OVER (
           PARTITION BY sport
           ORDER BY
             CASE WHEN status = 'live' THEN 0 ELSE 1 END,
             start_time ASC NULLS LAST,
             id DESC
         ) AS rn
         FROM matches
       ) ranked
       WHERE rn <= 100
       ORDER BY
         CASE WHEN status = 'live' THEN 0 ELSE 1 END,
         start_time ASC NULLS LAST,
         id DESC`
    );

    const cricket = [];
    const football = [];
    const tennis = [];
    const other = [];

    for (const row of result.rows) {
      const m = formatMatch(row);
      if (m.data_stale) m.stale_label = req.t('matches_stale_badge');
      if (m.sport === 'football') football.push(m);
      else if (m.sport === 'tennis') tennis.push(m);
      else if (m.sport === 'cricket') cricket.push(m);
      else other.push(m);
    }

    const payload = { success: true, cricket, football, tennis, other };
    cache.set(CACHE_KEY, payload, 10).catch(() => {}); // 10s TTL — live data stays fresh
    res.json(payload);
  } catch (err) {
    console.error('matches/api/live error:', err.message);
    res.json({ success: true, cricket: [], football: [], tennis: [], other: [] });
  }
});

// "My Bets" প্যানেলের ডেটা: লগইন করা ইউজারের নিজের বাজি — সিঙ্গেল (bets) ও অ্যাকুমুলেটর (accumulators),
// নতুন থেকে পুরনো, একসাথে। user_id সবসময় সেশন থেকে; ম্যাচ/মার্কেট মুছে গেলেও LEFT JOIN-এ সারি হারায় না।
//   ?limit=1..100 (ডিফল্ট 50)  ?status=open|won|lost|void|other  ?demo=0|1 (অ্যাকুমুলেটর ডেমো হয় না)
//   ?before=<nextBefore> — যুগ্ম কার্সার "<created_at µs>_<kind>_<id>" (kind: 1 সিঙ্গেল, 0 অ্যাকা);
//   পুরনো ক্লায়েন্টের শুধু-সংখ্যা before = সিঙ্গেল বেট id।
const { statusGroup, statusSql } = require('../services/betStatus');
const TS_US = (alias) => `(EXTRACT(EPOCH FROM ${alias}.created_at) * 1000000)::bigint`;

function parseMyBetsCursor(raw) {
  const s = String(raw || '');
  const m = /^(\d{1,20})_([01])_(\d{1,12})$/.exec(s);
  if (m) return { ts: m[1], kind: Number(m[2]), id: Number(m[3]) };
  const legacy = parseInt(s, 10);
  if (Number.isSafeInteger(legacy) && legacy > 0 && String(legacy) === s) return { legacyId: legacy };
  return null;
}

// এই টেবিলের (kind) সারি কার্সারের পরে কিনা: (ts, kind, id) ক্রমে ছোট
function cursorSql(alias, kind, cur, params) {
  if (!cur) return '';
  if (cur.legacyId) {
    if (kind !== 1) return 'AND false';
    params.push(cur.legacyId);
    return `AND ${alias}.id < $${params.length}`;
  }
  params.push(cur.ts, cur.kind, cur.id);
  const [pTs, pKind, pId] = [params.length - 2, params.length - 1, params.length];
  return `AND (${TS_US(alias)} < $${pTs}::bigint OR (${TS_US(alias)} = $${pTs}::bigint AND
          (${kind} < $${pKind}::int OR (${kind} = $${pKind}::int AND ${alias}.id < $${pId}::int))))`;
}

router.get('/api/my-bets', isAuth, async (req, res) => {
  try {
    const userId = req.session.user.id;
    const limit = Math.min(Math.max(parseInt(req.query.limit, 10) || 50, 1), 100);
    const cur = parseMyBetsCursor(req.query.before);
    const group = String(req.query.status || '').toLowerCase();
    const demo = req.query.demo === '1' ? true : req.query.demo === '0' ? false : null;

    const bp = [userId, limit + 1];
    const bCursor = cursorSql('b', 1, cur, bp);
    let bDemo = '';
    if (demo !== null) { bp.push(demo); bDemo = `AND COALESCE(b.is_demo, false) = $${bp.length}`; }
    const singles = (await pool.query(
      `SELECT b.id, b.match_id, b.runner, b.odd, b.stake, b.status, b.created_at, ${TS_US('b')} AS ts_us,
              b.bet_type, b.liability, b.potential_payout,
              COALESCE(b.is_demo, false) AS is_demo, mk.name AS market_name,
              mk.type AS market_type, mk.odds AS market_odds, mk.depth AS market_depth,
              mk.runner_status AS market_runner_status, m.team_a, m.team_b,
              m.start_time AS match_start_time, m.league AS match_league, m.sport AS match_sport,
              COALESCE(NULLIF(m.title, ''), m.team_a || ' vs ' || m.team_b) AS match_name
         FROM bets b
         LEFT JOIN matches m ON m.id = b.match_id
         LEFT JOIN markets mk ON mk.id = b.market_id
        WHERE b.user_id = $1 ${bCursor} ${statusSql(group, 'b.status')} ${bDemo}
        ORDER BY b.created_at DESC, b.id DESC
        LIMIT $2`,
      bp
    )).rows.map((b) => ({ kind: 1, row: b }));

    let accas = [];
    if (demo !== true) {
      const ap = [userId, limit + 1];
      const aCursor = cursorSql('a', 0, cur, ap);
      accas = (await pool.query(
        `SELECT a.id, a.stake, a.total_odd, a.potential_win, a.selection_count, a.status, a.created_at, ${TS_US('a')} AS ts_us,
                COALESCE(json_agg(json_build_object('market', s.market_name, 'runner', s.runner, 'odd', s.odd, 'status', s.status,
                                  'matchName', COALESCE(NULLIF(m.title, ''), m.team_a || ' vs ' || m.team_b)) ORDER BY s.id)
                         FILTER (WHERE s.id IS NOT NULL), '[]') AS legs
           FROM accumulators a
           LEFT JOIN accumulator_selections s ON s.acca_id = a.id
           LEFT JOIN matches m ON m.id = s.match_id
          WHERE a.user_id = $1 ${aCursor} ${statusSql(group, 'a.status')}
          GROUP BY a.id
          ORDER BY a.created_at DESC, a.id DESC
          LIMIT $2`,
        ap
      )).rows.map((a) => ({ kind: 0, row: a }));
    }

    // দুই তালিকা মিলিয়ে (created_at, kind, id) অবরোহী ক্রমে; limit+1 শুধু "আরও আছে কি না" জানতে
    const merged = singles.concat(accas).sort((x, y) => {
      const dx = BigInt(y.row.ts_us) - BigInt(x.row.ts_us);
      if (dx !== 0n) return dx > 0n ? 1 : -1;
      if (y.kind !== x.kind) return y.kind - x.kind;
      return y.row.id - x.row.id;
    });
    const hasMore = merged.length > limit;
    const page = merged.slice(0, limit);

    const bets = page.map(({ kind, row: b }) => {
      if (kind === 0) {
        const legs = Array.isArray(b.legs) ? b.legs : [];
        const g = statusGroup(b.status);
        const stake = Number(b.stake);
        const potential = Number(b.potential_win) || 0;
        return {
          type: 'acca',
          id: b.id,
          matchId: null,
          matchName: legs.map((l) => l.matchName).filter(Boolean).join(' • ') || 'Accumulator',
          market: `Accumulator (${legs.length || b.selection_count})`,
          selection: legs.map((l) => l.runner).filter(Boolean).join(', '),
          legs: legs.map((l) => ({ ...l, odd: Number(l.odd) })),
          betType: 'back',
          odd: Number(b.total_odd),
          stake,
          liability: 0,
          potentialReturn: potential,
          status: b.status || 'pending',
          statusGroup: g,
          payout: g === 'won' ? potential : g === 'lost' ? 0 : g === 'void' ? stake : null,
          teamA: '', teamB: '', league: '', sport: '', startTime: null,
          demo: false,
          createdAt: b.created_at,
          cursor: `${b.ts_us}_0_${b.id}`
        };
      }
      // runner কলামে কাঁচা key ('0', '1x', ...) থাকে; ইউজারকে দেখাতে মার্কেট-লেআউটের লেবেল (ফিড-নামসহ) লাগে।
      let selection = b.runner || '';
      try {
        const hit = runnersFor(
          { type: b.market_type, odds: b.market_odds, depth: b.market_depth, runner_status: b.market_runner_status },
          b.team_a, b.team_b
        ).find(x => String(x.key) === String(b.runner));
        if (hit && hit.label) selection = hit.label;
      } catch (_) { /* মার্কেট মুছে গেলে কাঁচা key-ই দেখাও */ }
      const betType = normalizeBetType(b.bet_type) || 'back';
      const stake = Number(b.stake);
      const odd = Number(b.odd);
      const liability = betType === 'lay' ? Number(b.liability) || 0 : 0;
      const stored = b.potential_payout != null ? Number(b.potential_payout) : NaN;
      // বসানোর সময়ের potential_payout; পুরনো সারিতে (০/NULL) layBet-এর সূত্র (Lay = stake + liability)
      const potentialReturn = Number.isFinite(stored) && stored > 0 ? stored : calcPotentialPayout(betType, stake, odd);
      const g = statusGroup(b.status);
      return {
        type: 'single',
        id: b.id,
        matchId: b.match_id,
        matchName: b.match_name || '',
        market: b.market_name || '',
        selection,
        betType,
        odd,
        stake,
        liability,
        potentialReturn,
        status: b.status || 'pending',
        statusGroup: g,
        // ফেরত: won → potential (ফাঁকা হলে settlementCredit), void → আটকে রাখা অঙ্ক (Back stake / Lay liability,
        // services/settlement.js refundAmount-এর নিয়ম), lost → 0, বাকিগুলো null।
        payout: g === 'won'
          ? (Number.isFinite(stored) && stored > 0 ? stored : settlementCredit({ bet_type: betType, stake, odd, liability }, true))
          : g === 'lost' ? 0 : g === 'void' ? (betType === 'lay' ? liability : stake) : null,
        teamA: b.team_a || '',
        teamB: b.team_b || '',
        league: b.match_league || '',
        sport: b.match_sport || '',
        startTime: b.match_start_time || null,
        demo: !!b.is_demo,
        createdAt: b.created_at,
        cursor: `${b.ts_us}_1_${b.id}`
      };
    });
    const nextBefore = hasMore && bets.length ? bets[bets.length - 1].cursor : null;
    bets.forEach((b) => { delete b.cursor; });
    const body = { success: true, bets, hasMore, nextBefore };
    // ট্যাব-কাউন্ট শুধু প্রথম পাতায় (কার্সার ছাড়া); অ্যাকুমুলেটর ও ?demo ফিল্টার সহ।
    if (!cur) {
      const cp = [userId];
      let cDemo = '';
      if (demo !== null) { cp.push(demo); cDemo = `AND COALESCE(is_demo, false) = $2`; }
      const countSql = (table, extra) => `
        SELECT COUNT(*)::int AS total,
               COUNT(*) FILTER (WHERE true ${statusSql('open', 'status')})::int AS open,
               COUNT(*) FILTER (WHERE true ${statusSql('won', 'status')})::int AS won,
               COUNT(*) FILTER (WHERE true ${statusSql('lost', 'status')})::int AS lost,
               COUNT(*) FILTER (WHERE true ${statusSql('void', 'status')})::int AS void,
               COUNT(*) FILTER (WHERE true ${statusSql('other', 'status')})::int AS other
          FROM ${table} WHERE user_id = $1 ${extra}`;
      const c1 = (await pool.query(countSql('bets', cDemo), cp)).rows[0];
      const c2 = demo === true
        ? { total: 0, open: 0, won: 0, lost: 0, void: 0, other: 0 }
        : (await pool.query(countSql('accumulators', ''), [userId])).rows[0];
      body.counts = {};
      for (const k of ['total', 'open', 'won', 'lost', 'void', 'other']) body.counts[k] = c1[k] + c2[k];
      body.counts.acca = c2.total;
    }
    res.json(body);
  } catch (err) {
    console.error('matches/api/my-bets error:', err.message);
    res.status(500).json({ success: false, bets: [] });
  }
});

// ত্রুটিপূর্ণ id (abc, 1e309, ইত্যাদি) আগে সরাসরি PostgreSQL-এ পৌঁছে 22P02/22003 এরর
// ঘটাত, তারপর catch ব্লক ধরে রিডাইরেক্ট করত। ইউজার নিরাপদ উত্তরই পেত, কিন্তু প্রতিটা
// এমন রিকোয়েস্টে অপ্রয়োজনীয় DB রাউন্ড-ট্রিপ হতো। এখন রুটে ঢোকার আগেই যাচাই হয়;
// গন্তব্য আগের catch ব্লকের মতোই।
router.get('/:id', requireIntParam('id', '/matches'), async (req, res) => {
  try {
    const matchRes = await pool.query(`SELECT id, title, team_a, team_b, sport, status, score_a, score_b, overs, league, live_data, logo_a, logo_b, provider, synced_at, start_time FROM matches WHERE id = $1`, [req.params.id]);
    const row = matchRes.rows[0];
    if (!row) return res.redirect('/matches');

    const match = {
      id: row.id,
      title: row.title,
      teams: [row.team_a || 'Team A', row.team_b || 'Team B'],
      sport: row.sport,
      status: row.status || 'Upcoming',
      score_a: row.score_a,
      score_b: row.score_b,
      overs: row.overs,
      league: row.league,
      live: liveForClient(row.sport, row.live_data),
      logo_a: row.logo_a || null,
      logo_b: row.logo_b || null
    };

    let markets = [];
    try {
      // হাতে/পুরনো সিঙ্কে তৈরি ম্যাচে মার্কেট না থাকলে এখানেই তৈরি হয়ে যাবে
      await ensureDefaultMarkets(row.id, row.status);
      const marketRes = await pool.query(
        `SELECT id, match_id, type, name, odds, status, depth, market_key, runner_status, updated_at FROM markets WHERE match_id = $1 AND status IN ('open','suspended') ORDER BY id ASC`,
        [req.params.id]
      );
      markets = marketRes.rows;
    } catch (mErr) {
      console.error('markets fetch error:', mErr.message);
    }

    const marketView = buildMarketView(markets, match);
    let minBet = 10, maxBet = 100000;
    try {
      minBet = Number(await getSetting('min_bet')) || minBet;
      maxBet = Number(await getSetting('max_bet')) || maxBet;
    } catch (_) { /* ডিফল্ট ব্যবহার */ }

    res.render('match-detail', {
      match,
      markets,
      marketView,
      matchStale: annotateStale(row).data_stale, // A1 (row = DB সারি; `match` ছাঁটা অবজেক্টে provider/synced_at নেই)
      minBet,
      maxBet,
      user: req.session ? req.session.user : null
    });
  } catch (err) {
    console.error('match-detail error:', err.message);
    res.redirect('/matches');
  }
});

// Market JSON for a tab: GET /matches/:id/markets?tab=all|popular|match|goals|btts|set|games|…
// Cached ~2s in Redis (falls back to DB when Redis is down) so tab switches and
// reconnect re-syncs never hammer Postgres during live matches.
router.get('/:id/markets', async (req, res) => {
  const id = parseInt(req.params.id, 10);
  if (!Number.isInteger(id) || id <= 0) return res.status(400).json({ success: false, message: 'Invalid match id' });
  const tab = String(req.query.tab || 'all').slice(0, 20);
  try {
    const view = await cache.getOrSet(`match:marketview:${id}`, 2, async () => {
      const mr = await pool.query('SELECT id, sport, team_a, team_b, status, provider, synced_at FROM matches WHERE id = $1', [id]);
      if (!mr.rows[0]) return null;
      const mk = await pool.query(
        `SELECT id, match_id, type, name, odds, status, depth, market_key, runner_status, updated_at FROM markets WHERE match_id = $1 AND status IN ('open','suspended') ORDER BY id ASC`, [id]);
      const v = buildMarketView(mk.rows, { sport: mr.rows[0].sport, teams: [mr.rows[0].team_a || 'Team A', mr.rows[0].team_b || 'Team B'] });
      v.data_stale = annotateStale(mr.rows[0]).data_stale; // A1
      return v;
    });
    if (!view) return res.status(404).json({ success: false, message: 'Match not found' });
    res.json({ success: true, tab, tabs: view.tabs, markets: filterMarketView(view, tab), data_stale: view.data_stale === true });
  } catch (err) {
    console.error('market tab error:', err.message);
    res.status(500).json({ success: false, message: 'Server error' });
  }
});

// প্রতি ইউজারে মিনিটে ৬০টা বাজির অনুরোধ — হাতে খেলার চেয়ে অনেক বেশি, স্ক্রিপ্টের চেয়ে কম
const betLimiter = createLimiter('match-bet', {
  windowMs: 60 * 1000,
  max: 60,
  keyGenerator: userOrIpKey,
  message: (req) => req.t('common_rate_limited')
});
router.post('/:id/bet', isAuth, betLimiter, requireFeature('sports_betting'), async (req, res) => {
  const userId = req.session.user.id;
  const matchId = Number(req.params.id);
  if (!Number.isSafeInteger(matchId) || matchId <= 0) {
    return res.status(400).json({ success: false, message: 'Invalid match id' });
  }
  const { market_id, runner, demo } = req.body;
  // ডেমো মোড নেই (মালিকের সিদ্ধান্ত, ডিসেম্বর ২০২৬)। demo চাইলে আসল টাকায় চুপচাপ বাজি নয় — স্পষ্ট প্রত্যাখ্যান।
  if (demo !== undefined && demo !== null && demo !== false && !['false', '0', ''].includes(String(demo))) {
    return res.status(400).json({ success: false, code: 'DEMO_DISABLED', message: req.t('demo_not_available') });
  }
  // One contract: `bet_type` is canonical, `side` is accepted as an alias. If both are sent they
  // must agree, and any unknown value is rejected — never silently downgraded to Back.
  const rawType = req.body.bet_type !== undefined ? req.body.bet_type : req.body.side;
  if (req.body.bet_type !== undefined && req.body.side !== undefined &&
      normalizeBetType(req.body.bet_type) !== normalizeBetType(req.body.side)) {
    return res.status(400).json({ success: false, message: 'bet_type and side disagree' });
  }
  const betType = normalizeBetType(rawType);
  if (!betType) {
    return res.status(400).json({ success: false, message: 'Invalid bet type' });
  }
  const marketIdNum = Number(market_id);
  if (!Number.isSafeInteger(marketIdNum) || marketIdNum <= 0) {
    return res.status(400).json({ success: false, message: req.t('matches_market_not_found') });
  }
  const stake = (typeof req.body.stake === 'number' || typeof req.body.stake === 'string') ? Number(req.body.stake) : NaN;
  // Optional idempotency key: a retry with the same key can never place (or charge) twice.
  const rawRef = req.get('Idempotency-Key') || req.body.client_ref;
  const clientRef = rawRef ? String(rawRef).slice(0, 64) : null;
  if (clientRef && !/^[A-Za-z0-9_-]{8,64}$/.test(clientRef)) {
    return res.status(400).json({ success: false, message: 'Invalid idempotency key' });
  }

  const minBetRaw = Number(await getSetting('min_bet'));
  const maxBetRaw = Number(await getSetting('max_bet'));
  const minBet = Number.isFinite(minBetRaw) && minBetRaw > 0 ? minBetRaw : 10;
  const maxBet = Number.isFinite(maxBetRaw) && maxBetRaw >= minBet ? maxBetRaw : 50000;
  if (!Number.isInteger(stake) || stake < minBet) {
    return res.status(400).json({ success: false, message: req.t('bet_min_amount').replace('{value}', minBet) });
  }
  if (stake > maxBet) {
    return res.status(400).json({ success: false, message: req.t('bet_max_amount').replace('{value}', maxBet) });
  }

  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    // মার্কেটটা সত্যিই এই ম্যাচেরই কি না — আগে যাচাই হতো না।
    //
    // ক্লায়েন্ট `matchId` ও `market_id` আলাদাভাবে পাঠায়, আর কোয়েরি শুধু
    // market_id ধরে মার্কেট তুলত। ফলে A ম্যাচের পাতা থেকে B ম্যাচের একটা
    // খোলা মার্কেটের আইডি পাঠিয়ে দিলে বাজিটা `bets.match_id = A` অথচ
    // `bets.market_id = B` নিয়ে বসে যেত। সেটেলমেন্ট চলে মার্কেট ধরে, আর
    // রিপোর্টিং চলে ম্যাচ ধরে — দুটো আর মেলে না, এবং একটা শেষ হয়ে যাওয়া
    // ম্যাচের ফলাফল জেনে অন্য ম্যাচের নামে বাজি ধরার সুযোগ তৈরি হয়।
    // Idempotent replay: same user + same key => return the original bet, charge nothing.
    if (clientRef) {
      const dup = await client.query(
        'SELECT id, bet_type, liability, potential_payout, is_demo FROM bets WHERE user_id = $1 AND client_ref = $2', [userId, clientRef]);
      if (dup.rows[0]) {
        await client.query('ROLLBACK');
        return res.json({ success: true, duplicate: true, betId: dup.rows[0].id, betType: dup.rows[0].bet_type,
          liability: dup.rows[0].liability, potentialPayout: dup.rows[0].potential_payout, message: req.t('matches_bet_placed') });
      }
    }

    // Lock order is always matches -> markets (same as the feed ingest), FOR SHARE so concurrent
    // bets don't block each other but a feed/admin suspend (FOR UPDATE) waits for in-flight bets.
    const mt = await client.query('SELECT status, provider, synced_at FROM matches WHERE id = $1 FOR SHARE', [matchId]);
    if (!mt.rows[0]) {
      await client.query('ROLLBACK');
      return res.status(404).json({ success: false, message: req.t('matches_market_not_found') });
    }
    if (BETTING_CLOSED_MATCH_STATUSES.has(String(mt.rows[0].status || '').toLowerCase())) {
      await client.query('ROLLBACK');
      return res.status(409).json({ success: false, code: 'MATCH_CLOSED', message: req.t('matches_market_closed') });
    }
    // A1: fail-closed — প্রোভাইডার/ফিড-সিঙ্ক করা ম্যাচের ডেটা বাসি হলে বাজি নেওয়া হয় না (বাসি অডসে বাজি নয়)।
    const fresh = assessMatchFreshness(mt.rows[0]);
    if (fresh.stale) {
      await client.query('ROLLBACK');
      console.error(`[STALE_DATA] বাজি প্রত্যাখ্যাত: match=${matchId} reason=${fresh.reason} ageMs=${fresh.ageMs}`);
      return res.status(503).json({ success: false, code: 'STALE_ODDS', message: req.t('matches_data_stale') });
    }
    // K10: স্পোর্টস ডেটা-প্রোভাইডার অটো/ম্যানুয়াল সাসপেন্ড থাকলে শুধু *নতুন* বাজি 503 (STALE_ODDS পথের মতোই)।
    // চলমান বাজি, সেটলমেন্ট ও পেআউট এই পথ ব্যবহার করে না — সেগুলো কখনো আটকায় না। ফেইল-ওপেন।
    if (await autoSuspend.getMatchProviderSuspension(mt.rows[0].provider)) {
      await client.query('ROLLBACK');
      console.warn(`[AUTO_SUSPEND] বাজি প্রত্যাখ্যাত (প্রোভাইডার সাসপেন্ড): match=${matchId}`);
      return res.status(503).json({ success: false, code: 'STALE_ODDS', suspended: true, message: req.t('auto_suspend_sports_msg') });
    }
    const m = await client.query(
      `SELECT * FROM markets WHERE id = $1 AND match_id = $2 FOR SHARE`,
      [marketIdNum, matchId]
    );
    if (!m.rows[0]) {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, message: req.t('matches_market_not_found') });
    }
    if (m.rows[0].status !== 'open') {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, message: req.t('matches_market_closed') });
    }

    // অডস সার্ভার থেকেই নির্ধারিত। আগে req.body.odd সরাসরি bets.odd-এ যেত, আর
    // সেটেলমেন্ট পেআউট হিসাব করে stake * bets.odd দিয়ে — ফলে বড় odd পাঠিয়ে
    // যেকোনো পরিমাণ টাকা তোলা যেত। ক্লায়েন্টের পাঠানো odd এখন উপেক্ষিত।
    if (isRunnerSuspended(m.rows[0], runner)) {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, code: 'RUNNER_SUSPENDED', message: 'This selection is suspended' });
    }
    // Back uses the stored back price; Lay uses the feed's lay price (no default).
    const oddNum = betType === 'lay' ? resolveLayOdd(m.rows[0], runner) : resolveOdd(m.rows[0], runner);
    if (oddNum === null) {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, message: req.t('matches_invalid_odds') });
    }

    // Back risks the stake; Lay risks the liability = stake * (odd - 1).
    const liability = betType === 'lay' ? calcLiability(stake, oddNum) : 0;
    const risk = calcRisk(betType, stake, oddNum);
    const potentialPayout = calcPotentialPayout(betType, stake, oddNum);
    if (risk > maxBet) {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, message: req.t('bet_max_amount').replace('{value}', maxBet) });
    }

    const dayLimit = await dailyBetLimitHit(client, userId);
    if (dayLimit !== null) {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, code: 'DAILY_BET_LIMIT', message: req.t('bet_daily_limit').replace('{value}', dayLimit) });
    }

    const balanceCol = 'coins';
    const upd = await client.query(
      `UPDATE users SET ${balanceCol} = ${balanceCol} - $1 WHERE id = $2 AND ${balanceCol} >= $1 RETURNING ${balanceCol}`,
      [risk, userId]
    );
    if (upd.rowCount === 0) {
      await client.query('ROLLBACK');
      return res.status(400).json({ success: false, message: req.t('payment_insufficient_coins') });
    }

    const ins = await client.query(
      `INSERT INTO bets (user_id, match_id, market_id, market_type, runner, odd, stake, status, is_demo,
                         bet_type, side, liability, potential_payout, client_ref)
       VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending', $8, $9, $9, $10, $11, $12) RETURNING id`,
      [userId, matchId, marketIdNum, m.rows[0].type, runner || null, oddNum, stake, false,
       betType, liability, potentialPayout, clientRef]
    );
    const betId = ins.rows[0].id;

    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description, ref_bet_id)
       VALUES ($1, $2, $3, $4, $5)`,
      [userId, -risk, betType === 'lay' ? 'lay_bet' : 'bet',
       `${betType === 'lay' ? 'লে (লায়াবিলিটি)' : 'বেট'}: ${m.rows[0].name}`, betId]
    );

    // Turnover V2: Sports টার্নওভার বেট settle হওয়ার পর (services/settlement.js) যোগ হয় —
    // বেট প্লেসের সময় একই transaction-এ নয়।
    await client.query('COMMIT');

    if (req.session.user) req.session.user.coins = upd.rows[0].coins;
    emitMyBetsChanged(userId, 'placed');
    broadcastDemoStats().catch(e => console.error('demo stats:', e.message));

    // গৌণ হিসাব (দৈনিক টার্নওভার, কমিশন, ক্যাশব্যাক, VIP, মিশন, পয়েন্ট, ব্যাজ) কিউতে — প্রতিটি ধাপ
    // ঠিক একবার (services/queueHandlers.js sports_bet_effects, ref = bet:<id>)। কিউ worker চালু না থাকলে
    // (যেমন PROCESS_ROLE=web) এখনই ইনলাইনে চলে; ব্যর্থ হলে কিউতে যায়। ref একই, তাই দুবার নয়।
    {
      const queue = require('../services/queue');
      const effects = { betId: ins.rows[0].id, userId, risk };
      (async () => {
        if (await queue.hasLiveQueueWorker() && await queue.enqueue('sports_bet_effects', effects)) return;
        try {
          await require('../services/queueHandlers').runSportsBetEffects(effects);
        } catch (e) {
          // বাকি ধাপ কিউতে — once() আগে সফল ধাপ আর চালাবে না
          console.error('sports bet effects (inline):', e.message);
          await queue.enqueue('sports_bet_effects', effects);
        }
      })().catch(e => console.error('sports bet effects:', e.message));
    }

    res.json({ success: true, message: req.t('matches_bet_placed'), betType, liability, potentialPayout, newBalance: upd.rows[0].coins });
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    if (err && err.code === '23505' && clientRef) {
      return res.status(409).json({ success: false, code: 'DUPLICATE_REQUEST', message: 'Duplicate request' });
    }
    console.error('bet error:', err.message);
    res.status(500).json({ success: false, message: req.t('common_server_error_short') });
  } finally {
    client.release();
  }
});

module.exports = router;
