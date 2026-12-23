const express = require('express');
const { requireIntParam } = require('../middleware/validate');
const router = express.Router();
const { requireFeature } = require('../middleware/featureGate');

// পুরো রাউটারে ফিচার গেট — নির্দিষ্ট রুট নয়, রাউটার-লেভেলে বসানো হয়েছে
// যাতে ভবিষ্যতে যোগ হওয়া সাব-রুটও আপনাআপনি সুরক্ষিত থাকে, আর সরাসরি
// URL দিয়ে কোনো পথ বাদ পড়ে না যায়।
router.use(requireFeature('tournaments'));

const { pool } = require('../db');
const { withPublicNames } = require('../utils/publicName');
const { isAuth } = require('../middleware/auth');

// দ্রষ্টব্য: tournaments টেবিলে কোনো `title` কলাম নেই (migrations.js — id, name, sport,
// description, entry_fee, prize_pool, max_participants, start_date, end_date, status,
// created_at)। নিচের কোয়েরিতে আগে অস্তিত্বহীন title কলামটাও রেফার করা হতো, ফলে প্রতিবার
// "column does not exist" (SQLSTATE 42703) এরর হতো এবং catch ব্লক নীরবে
// `tournaments: []` রেন্ডার করত — /tournaments পেজে কখনোই কোনো টুর্নামেন্ট দেখা যেত না,
// অথচ HTTP 200 আসায় সমস্যাটা ধরা পড়ত না। name কলামটা NOT NULL, তাই সেটাই যথেষ্ট।
router.get('/', async (req, res) => {
  try {
    const tournaments = await pool.query(`
      SELECT
        t.id, t.name, t.sport, t.description, t.entry_fee, t.prize_pool, t.max_participants, t.start_date, t.end_date, t.status,
        COALESCE(t.name, 'টুর্নামেন্ট') as display_name,
        COUNT(tp.user_id) as participant_count
      FROM tournaments t
      LEFT JOIN tournament_participants tp ON t.id = tp.tournament_id
      GROUP BY t.id
      ORDER BY t.created_at DESC
    `);
    res.render('tournaments', { tournaments: tournaments.rows });
  } catch (err) {
    console.error('Tournaments error:', err);
    res.render('tournaments', { tournaments: [] });
  }
});

// মোডালের শুধু-পড়া তালিকা/বিস্তারিত (শুধু SELECT; জয়েন/ফি লজিক ছোঁয়া হয়নি)। end_date TIMESTAMP (tz ছাড়া),
// অ্যাডমিন যে ঘড়ির সময় লেখে সেটাকে ব্যবসায়িক টাইমজোনের সময় ধরা হয়।
const businessTimeT = require('../utils/businessTime');
const _tnCache = { at: 0, body: null };
router.get('/api/list', isAuth, async (req, res) => {
  try {
    res.set('Cache-Control', 'no-store');
    if (_tnCache.body && Date.now() - _tnCache.at < 10000) return res.json(_tnCache.body);
    const r = await pool.query(
      `SELECT t.id, COALESCE(t.name, 'টুর্নামেন্ট') AS name, t.sport, t.entry_fee, t.prize_pool, t.max_participants, t.status,
              COUNT(tp.user_id)::int AS participants,
              CASE WHEN t.end_date IS NULL THEN NULL
                   ELSE GREATEST(0, EXTRACT(EPOCH FROM (t.end_date - (now() AT TIME ZONE $1::text))))::int END AS seconds_left
         FROM tournaments t LEFT JOIN tournament_participants tp ON tp.tournament_id = t.id
        GROUP BY t.id ORDER BY t.created_at DESC LIMIT 20`,
      [businessTimeT.sqlTimezone()]
    );
    const body = { ok: true, items: r.rows.map((x) => ({
      id: x.id, name: x.name, sport: x.sport, entryFee: Number(x.entry_fee) || 0, prizePool: Number(x.prize_pool) || 0,
      max: Number(x.max_participants) || 0, status: x.status, participants: x.participants, secondsLeft: x.seconds_left
    })) };
    _tnCache.at = Date.now(); _tnCache.body = body;
    res.json(body);
  } catch (err) {
    console.error('tournaments api list error:', err.message);
    res.json({ ok: false });
  }
});

router.get('/api/:id/summary', requireIntParam('id', '/tournaments'), isAuth, async (req, res) => {
  try {
    res.set('Cache-Control', 'no-store');
    const r = await pool.query(
      `SELECT t.id, COALESCE(t.name, 'টুর্নামেন্ট') AS name, t.sport, t.entry_fee, t.prize_pool, t.max_participants, t.status,
              (SELECT COUNT(*)::int FROM tournament_participants WHERE tournament_id = t.id) AS participants,
              EXISTS (SELECT 1 FROM tournament_participants WHERE tournament_id = t.id AND user_id = $3) AS joined,
              CASE WHEN t.end_date IS NULL THEN NULL
                   ELSE GREATEST(0, EXTRACT(EPOCH FROM (t.end_date - (now() AT TIME ZONE $2::text))))::int END AS seconds_left
         FROM tournaments t WHERE t.id = $1`,
      [req.params.id, businessTimeT.sqlTimezone(), req.session.user.id]
    );
    const x = r.rows[0];
    if (!x) return res.json({ ok: false });
    res.json({ ok: true, item: {
      id: x.id, name: x.name, sport: x.sport, entryFee: Number(x.entry_fee) || 0, prizePool: Number(x.prize_pool) || 0,
      max: Number(x.max_participants) || 0, status: x.status, participants: x.participants, joined: !!x.joined, secondsLeft: x.seconds_left
    } });
  } catch (err) {
    console.error('tournaments api summary error:', err.message);
    res.json({ ok: false });
  }
});

// ত্রুটিপূর্ণ id (abc, 1e309, ইত্যাদি) আগে সরাসরি PostgreSQL-এ পৌঁছে 22P02/22003 এরর
// ঘটাত, তারপর catch ব্লক ধরে রিডাইরেক্ট করত। ইউজার নিরাপদ উত্তরই পেত, কিন্তু প্রতিটা
// এমন রিকোয়েস্টে অপ্রয়োজনীয় DB রাউন্ড-ট্রিপ হতো। এখন রুটে ঢোকার আগেই যাচাই হয়;
// গন্তব্য আগের catch ব্লকের মতোই।
router.get('/:id', requireIntParam('id', '/tournaments'), isAuth, async (req, res) => {
  try {
    const t = await pool.query(`SELECT id, name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date, status, created_at, settled_at, refunded_at FROM tournaments WHERE id=$1`, [req.params.id]);
    if (!t.rows[0]) return res.redirect('/tournaments');

    const participants = await pool.query(`
      SELECT tp.id, tp.user_id, tp.joined_at, tp.final_rank, tp.prize_awarded, u.username, u.avatar, u.total_points,
        COALESCE(tp.points, 0) as points
      FROM tournament_participants tp
      JOIN users u ON tp.user_id = u.id
      WHERE tp.tournament_id = $1
      ORDER BY tp.points DESC
    `, [req.params.id]);

    const joined = await pool.query(`
      SELECT 1 FROM tournament_participants
      WHERE tournament_id=$1 AND user_id=$2
    `, [req.params.id, req.session.user.id]);

    const tournament = t.rows[0];
    tournament.name = tournament.name || 'টুর্নামেন্ট'; // title কলামটা বিদ্যমান নয়

    res.render('tournament-detail', {
      tournament,
      participants: withPublicNames(participants.rows, { idKey: 'user_id', ownId: req.session.user.id }),
      joined: !!joined.rows[0]
    });
  } catch (err) {
    console.error('Tournament detail error:', err);
    req.flash('error', req.t('tournaments_load_failed'));
    res.redirect('/tournaments');
  }
});

router.post('/:id/join', isAuth, async (req, res) => {
  const tId = req.params.id;
  const userId = req.session.user.id;
  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    // FOR UPDATE — অংশগ্রহণকারীর সীমা গোনা ও ঢোকানোর মাঝে যেন অন্য কেউ
    // ঢুকে না পড়ে। লক ছাড়া সমান্তরাল রিকোয়েস্টগুলো একই গুনতি দেখত এবং
    // সবাই সীমার নিচে আছে ভেবে ঢুকে যেত।
    const t = await client.query(`SELECT * FROM tournaments WHERE id=$1 FOR UPDATE`, [tId]);
    const tournament = t.rows[0];
    if (!tournament) {
      await client.query('ROLLBACK');
      return res.redirect('/tournaments');
    }

    // ==== জয়েন করার নিয়ম — আগে সার্ভারে কিছুই যাচাই হতো না ====
    // status, সময়সীমা ও সর্বোচ্চ অংশগ্রহণকারী — তিনটাই শুধু UI-তে দেখানো হতো, কিন্তু POST সরাসরি করলে সব উপেক্ষিত
    // হতো।
    if (tournament.status === 'completed' || tournament.status === 'cancelled') {
      await client.query('ROLLBACK');
      req.flash('error', req.t('tournaments_closed'));
      return res.redirect(`/tournaments/${tId}`);
    }

    const now = new Date();
    if (tournament.end_date && new Date(tournament.end_date) < now) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('tournaments_closed'));
      return res.redirect(`/tournaments/${tId}`);
    }

    // শুরু হয়ে যাওয়া টুর্নামেন্টে দেরিতে ঢোকা যাবে না — অন্যরা ইতিমধ্যে
    // পয়েন্ট জমিয়ে ফেলেছে, একই প্রাইজ পুলে দেরিতে ঢোকা অন্যায্য।
    if (tournament.start_date && new Date(tournament.start_date) < now) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('tournaments_already_started'));
      return res.redirect(`/tournaments/${tId}`);
    }

    const already = await client.query(
      `SELECT 1 FROM tournament_participants WHERE tournament_id=$1 AND user_id=$2`,
      [tId, userId]
    );
    if (already.rows[0]) {
      await client.query('ROLLBACK');
      req.flash('error', req.t('tournaments_already_joined'));
      return res.redirect(`/tournaments/${tId}`);
    }

    const maxParticipants = parseInt(tournament.max_participants) || 0;
    if (maxParticipants > 0) {
      const countRow = await client.query(
        `SELECT COUNT(*)::int AS c FROM tournament_participants WHERE tournament_id=$1`,
        [tId]
      );
      if (countRow.rows[0].c >= maxParticipants) {
        await client.query('ROLLBACK');
        req.flash('error', req.t('tournaments_full'));
        return res.redirect(`/tournaments/${tId}`);
      }
    }

    const entryFee = parseInt(tournament.entry_fee) || 0;

    if (entryFee > 0) {
      const upd = await client.query(
        `UPDATE users SET coins = coins - $1 WHERE id=$2 AND coins >= $1 RETURNING coins`,
        [entryFee, userId]
      );
      if (upd.rowCount === 0) {
        await client.query('ROLLBACK');
        req.flash('error', req.t('common_insufficient_coins_x'));
        return res.redirect(`/tournaments/${tId}`);
      }
      await client.query(
        `INSERT INTO coin_transactions (user_id, amount, type, description)
         VALUES ($1, $2, 'tournament_entry', 'Joined tournament')`,
        [userId, -entryFee]
      );
      if (req.session.user) req.session.user.coins = upd.rows[0].coins;
    }

    // entry_fee_paid — টুর্নামেন্ট বাতিল হলে ঠিক এই অঙ্কই ফেরত যাবে।
    // tournaments.entry_fee অ্যাডমিন পরে বদলাতে পারে, তাই ফেরতের সময় ওই কলামটা
    // দেখা যাবে না; যা কাটা হয়েছে তা এখানেই লিখে রাখা হচ্ছে।
    await client.query(
      `INSERT INTO tournament_participants (tournament_id, user_id, points, entry_fee_paid, joined_at)
       VALUES ($1, $2, 0, $3, NOW())`,
      [tId, userId, entryFee]
    );

    await client.query('COMMIT');

    const name = tournament.name || 'টুর্নামেন্ট'; // title কলামটা বিদ্যমান নয়
    req.flash('success', req.t('tournaments_joined').replace('{value}', name));
  } catch (err) {
    await client.query('ROLLBACK');
    console.error('Join tournament error:', err.message);
    req.flash('error', req.t('tournaments_join_failed'));
  } finally {
    client.release();
  }
  res.redirect(`/tournaments/${req.params.id}`);
});

module.exports = router;
