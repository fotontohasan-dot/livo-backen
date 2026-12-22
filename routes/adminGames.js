// routes/adminGames.js
// Games Management — List, Add, Edit, Toggle, Delete, Sort
// সব action admin_logs-এ audit হয়। isAdmin middleware দিয়ে সুরক্ষিত।

const express = require('express');
const router  = express.Router();
const { pool } = require('../db');
const { redirectBack } = require('../utils/redirectBack');
const { logAdminAction } = require('../services/fraudDetection');
const rbac = require('../services/rbac');
// catch ব্লকে কাঁচা err.message ফ্ল্যাশ/JSON-এ যেত — pg এরর মেসেজে টেবিল/কলাম/কনস্ট্রেইন্টের
// নাম ও সার্ভার পাথ থাকে, যা অ্যাডমিন ব্রাউজারে (এবং XSS হলে আক্রমণকারীর কাছে) পৌঁছাত।
// এখন ইচ্ছাকৃত ভ্যালিডেশন বার্তা ছাড়া বাকি সব জেনেরিক বাংলা বার্তায় রূপান্তরিত হয়।
const { publicMessage } = require('../utils/safeError');
const { t } = require('../utils/i18n');
const multer = require('multer');

const thumbUpload = multer({ storage: multer.memoryStorage(), defParamCharset: 'utf8', limits: { fileSize: 3 * 1024 * 1024, files: 1 } });

// what the bytes are, not what the file name or Content-Type claims
function imageType(buf) {
  if (!buf || buf.length < 12) return null;
  if (buf[0] === 0x89 && buf[1] === 0x50 && buf[2] === 0x4e && buf[3] === 0x47) return 'png';
  if (buf[0] === 0xff && buf[1] === 0xd8 && buf[2] === 0xff) return 'jpeg';
  if (buf.slice(0, 4).toString('ascii') === 'RIFF' && buf.slice(8, 12).toString('ascii') === 'WEBP') return 'webp';
  if (buf.slice(0, 3).toString('ascii') === 'GIF') return 'gif';
  return null;
}

// ==================== Validation ====================
const VALID_CATEGORIES = ['slots', 'live', 'sports', 'poker', 'casino', 'fishing', 'table'];
const VALID_BADGES     = ['', 'hot', 'pop', 'new', 'live'];
const SLUG_RE          = /^[a-z0-9-]+$/;

function makeSlug(name) {
  return name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 80);
}

// HTML-এ অর্থবহ অক্ষর (<, >, ", ', &) কোনো game field-এ গ্রহণ করা হয় না
const HTML_UNSAFE_RE = /[<>"'&]/;

function validateGame(body, lang = 'bn') {
  const errors = [];
  const name     = (body.name     || '').trim();
  const slug     = (body.slug     || '').trim() || makeSlug(name);
  const category = (body.category || '').trim();
  const provider = (body.provider || '').trim();
  const emoji    = (body.emoji    || '🎮').trim();
  const badge    = (body.badge    || '').trim();

  if (!name)                          errors.push(t(lang, 'admin_game_name_required'));
  else if (name.length > 100)         errors.push(t(lang, 'admin_game_name_too_long'));
  if (!slug || !SLUG_RE.test(slug))   errors.push(t(lang, 'admin_game_slug_format'));
  if (!VALID_CATEGORIES.includes(category)) errors.push(t(lang, 'admin_invalid_category_prefix') + category);
  if (!provider)                      errors.push(t(lang, 'admin_provider_required'));
  if (provider.length > 80)           errors.push(t(lang, 'admin_provider_name_too_long'));
  // PHASE 9 (XSS, defence in depth): name/provider হোমপেজে render হয়, তাই
  // HTML-অর্থবহ অক্ষর একেবারেই সংরক্ষণ করা হয় না। রেন্ডার-সময় escaping মূল
  // প্রতিরক্ষা; এটি দ্বিতীয় স্তর, যাতে ভবিষ্যতের কোনো নতুন render path
  // পুরনো তথ্য নিয়ে ঝুঁকিতে না পড়ে।
  if (HTML_UNSAFE_RE.test(provider)) errors.push(t(lang, 'admin_provider_invalid_characters'));
  if (HTML_UNSAFE_RE.test(name))     errors.push(t(lang, 'admin_game_name_invalid_characters'));
  if (emoji && HTML_UNSAFE_RE.test(emoji)) errors.push(t(lang, 'admin_game_name_invalid_characters'));
  if (!VALID_BADGES.includes(badge))  errors.push(t(lang, 'admin_invalid_badge_prefix') + badge);

  return { errors, data: { name, slug, category, provider, emoji: emoji.slice(0,4)||'🎮', badge: badge||null } };
}

// ==================== GET /admin/games ====================
router.get('/', rbac.requirePermission('games_manage'), async (req, res) => {
  try {
    const {
      category = 'all', provider = 'all', badge = 'all',
      status = 'all', q = '', page = '1'
    } = req.query;

    const conditions = [];
    const params     = [];

    if (category && category !== 'all') {
      if (category === 'hot') { params.push('hot'); conditions.push(`badge = $${params.length}`); }
      else { params.push(category); conditions.push(`category = $${params.length}`); }
    }
    if (provider && provider !== 'all') {
      params.push(provider); conditions.push(`provider = $${params.length}`);
    }
    if (badge === 'hot') {
      params.push('hot'); conditions.push(`badge = $${params.length}`);
    }
    if (status === 'active')   conditions.push('is_active = true');
    if (status === 'inactive') conditions.push('is_active = false');
    if (q.trim()) {
      params.push('%' + q.trim() + '%');
      conditions.push(`(name ILIKE $${params.length} OR slug ILIKE $${params.length} OR provider ILIKE $${params.length})`);
    }

    const where = conditions.length ? `WHERE ${conditions.join(' AND ')}` : '';

    const LIMIT  = 50;
    const offset = (Math.max(1, parseInt(page) || 1) - 1) * LIMIT;

    const countRes = await pool.query(`SELECT COUNT(*) FROM games ${where}`, params);
    const total    = parseInt(countRes.rows[0].count);

    const games = await pool.query(
      `SELECT * FROM games ${where} ORDER BY sort_order ASC, created_at DESC LIMIT $${params.length+1} OFFSET $${params.length+2}`,
      [...params, LIMIT, offset]
    );

    const totalRes  = await pool.query('SELECT COUNT(*) FROM games');
    const activeRes = await pool.query('SELECT COUNT(*) FROM games WHERE is_active = true');

    const providersInCategory = await pool.query(`
      SELECT provider, COUNT(*) AS count FROM games
      ${category && category !== 'all' && category !== 'hot' ? `WHERE category = $1` : ''}
      GROUP BY provider ORDER BY count DESC
    `, category && category !== 'all' && category !== 'hot' ? [category] : []);

    const bulkProviders = (await pool.query(
      `SELECT DISTINCT provider FROM games WHERE provider IS NOT NULL AND provider_game_id IS NOT NULL ORDER BY provider`
    )).rows.map((r) => r.provider);

    res.render('admin/games', {
      bulkProviders,
      games: games.rows,
      totalGames:   parseInt(totalRes.rows[0].count),
      activeGames:  parseInt(activeRes.rows[0].count),
      selectedCategory: category,
      selectedProvider: provider,
      selectedBadge:    badge,
      selectedStatus:   status,
      searchQ: q,
      providersInCategory: providersInCategory.rows,
      page:       Math.max(1, parseInt(page) || 1),
      totalPages: Math.max(1, Math.ceil(total / LIMIT)),
      total,
      success: req.flash('success'),
      error:   req.flash('error'),
      active: 'games'
    });
  } catch (err) {
    // আগে এখানে /admin-এ রিডাইরেক্ট হতো — অ্যাডমিন কেন গেম পেজে যেতে পারল না তার কোনো
    // ইঙ্গিত পেত না, আর err.message-এ DB internals ফ্ল্যাশ বার্তায় চলে যেত। এখন অন্য
    // তালিকা-পেজগুলোর মতোই পেজটাই রেন্ডার হয় loadError ব্যানারসহ (partials/load-error)।
    console.error('admin games list error:', err && err.stack ? err.stack : err);
    res.render('admin/games', {
      loadError: true,
      games: [], totalGames: 0, activeGames: 0,
      selectedCategory: 'all', selectedProvider: 'all', selectedBadge: 'all', selectedStatus: 'all',
      searchQ: '', providersInCategory: [], bulkProviders: [],
      page: 1, totalPages: 1, total: 0,
      success: [], error: [],
      active: 'games'
    });
  }
});

// ==================== POST /admin/games/add ====================
router.post('/add', rbac.requirePermission('games_manage'), async (req, res) => {
  const { errors, data } = validateGame(req.body, req.lang);

  if (errors.length) {
    req.flash('error', errors.join(' | '));
    return res.redirect('/admin/games');
  }

  try {
    // max sort_order + 1
    const sortRes = await pool.query('SELECT COALESCE(MAX(sort_order),0)+1 AS next FROM games');
    const nextSort = parseInt(sortRes.rows[0].next);

    const r = await pool.query(
      `INSERT INTO games (name, slug, emoji, category, provider, badge, sort_order, is_active)
       VALUES ($1,$2,$3,$4,$5,$6,$7,true) RETURNING id`,
      [data.name, data.slug, data.emoji, data.category, data.provider, data.badge, nextSort]
    );

    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_ADDED',
      `নতুন গেম যোগ: "${data.name}" (slug: ${data.slug}, category: ${data.category}, id: ${r.rows[0].id})`,
      req.ip
    );

    req.flash('success', req.t('admin_game_added').replace('{value}', data.name));
  } catch (err) {
    if (err.code === '23505') {
      req.flash('error', req.t('admin_slug_exists_use_another').replace('{value}', data.slug));
    } else {
      console.error('game add error:', err && err.stack ? err.stack : err);
      req.flash('error', publicMessage(err, req.t('admin_game_add_failed')));
    }
  }
  res.redirect('/admin/games');
});

// ==================== POST /admin/games/:id/edit ====================
router.post('/:id/edit', rbac.requirePermission('games_manage'), async (req, res) => {
  const id = parseInt(req.params.id);
  if (!id || isNaN(id)) { req.flash('error', req.t('admin_invalid_game_id')); return res.redirect('/admin/games'); }

  const { errors, data } = validateGame(req.body, req.lang);

  if (errors.length) {
    req.flash('error', errors.join(' | '));
    return res.redirect('/admin/games');
  }

  try {
    const existing = await pool.query('SELECT * FROM games WHERE id = $1', [id]);
    if (!existing.rows.length) { req.flash('error', req.t('admin_game_not_found')); return res.redirect('/admin/games'); }

    await pool.query(
      `UPDATE games SET name=$1, slug=$2, emoji=$3, category=$4, provider=$5, badge=$6 WHERE id=$7`,
      [data.name, data.slug, data.emoji, data.category, data.provider, data.badge, id]
    );

    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_EDITED',
      `গেম এডিট: id=${id} নাম="${data.name}" slug="${data.slug}" category="${data.category}" provider="${data.provider}" badge="${data.badge||'-'}"`,
      req.ip
    );

    req.flash('success', req.t('admin_game_updated').replace('{value}', data.name));
  } catch (err) {
    if (err.code === '23505') {
      req.flash('error', req.t('admin_slug_exists').replace('{value}', data.slug));
    } else {
      console.error('game edit error:', err && err.stack ? err.stack : err);
      req.flash('error', publicMessage(err, req.t('admin_game_update_failed')));
    }
  }
  res.redirect('/admin/games');
});

// ==================== POST /admin/games/:id/toggle ====================
router.post('/:id/toggle', rbac.requirePermission('games_manage'), async (req, res) => {
  const id = parseInt(req.params.id);
  if (!id || isNaN(id)) { req.flash('error', req.t('admin_invalid_game_id')); return res.redirect('/admin/games'); }

  try {
    const r = await pool.query(
      `UPDATE games SET is_active = NOT is_active WHERE id = $1 RETURNING name, is_active`,
      [id]
    );
    if (!r.rows.length) { req.flash('error', req.t('admin_game_not_found')); return res.redirect('/admin/games'); }

    const { name, is_active } = r.rows[0];
    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_STATUS_CHANGED',
      `গেম status পরিবর্তন: "${name}" (id=${id}) → ${is_active ? 'সক্রিয়' : 'নিষ্ক্রিয়'}`,
      req.ip
    );

    req.flash('success', req.t('admin_game_toggled').replace('{value1}', name).replace('{value2}', req.t(is_active ? 'admin_word_active' : 'admin_word_inactive')));
  } catch (err) {
    console.error('game toggle error:', err && err.stack ? err.stack : err);
    req.flash('error', publicMessage(err, req.t('admin_status_change_failed_db')));
  }
  redirectBack(req, res, '/admin/games');
});

// ==================== POST /admin/games/:id/delete ====================
router.post('/:id/delete', rbac.requirePermission('games_manage'), async (req, res) => {
  const id = parseInt(req.params.id);
  if (!id || isNaN(id)) { req.flash('error', req.t('admin_invalid_game_id')); return res.redirect('/admin/games'); }

  try {
    const existing = await pool.query('SELECT name, slug FROM games WHERE id = $1', [id]);
    if (!existing.rows.length) { req.flash('error', req.t('admin_game_not_found')); return res.redirect('/admin/games'); }

    const { name, slug } = existing.rows[0];
    await pool.query('DELETE FROM games WHERE id = $1', [id]);

    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_DELETED',
      `গেম মুছে ফেলা হয়েছে: "${name}" (slug=${slug}, id=${id})`,
      req.ip
    );

    req.flash('success', req.t('admin_game_deleted').replace('{value}', name));
  } catch (err) {
    console.error('game delete error:', err && err.stack ? err.stack : err);
    req.flash('error', publicMessage(err, req.t('admin_game_delete_failed')));
  }
  res.redirect('/admin/games');
});

// ==================== POST /admin/games/bulk-toggle ====================
router.post('/bulk-toggle', rbac.requirePermission('games_manage'), async (req, res) => {
  const { ids, action } = req.body;
  if (!ids || !action) { req.flash('error', req.t('admin_invalid_request')); return res.redirect('/admin/games'); }

  const idList = (Array.isArray(ids) ? ids : [ids]).map(Number).filter(n => n > 0);
  if (!idList.length) { req.flash('error', req.t('admin_no_game_selected')); return res.redirect('/admin/games'); }

  const isActive = action === 'activate';
  try {
    await pool.query(`UPDATE games SET is_active = $1 WHERE id = ANY($2)`, [isActive, idList]);
    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_BULK_TOGGLE',
      `${idList.length}টি গেম ${isActive ? 'সক্রিয়' : 'নিষ্ক্রিয়'} করা হয়েছে (ids: ${idList.join(',')})`,
      req.ip
    );
    req.flash('success', req.t('admin_games_bulk_toggled').replace('{value1}', idList.length).replace('{value2}', req.t(isActive ? 'admin_word_active' : 'admin_word_inactive')));
  } catch (err) {
    console.error('bulk toggle error:', err && err.stack ? err.stack : err);
    req.flash('error', publicMessage(err, req.t('admin_bulk_toggle_failed')));
  }
  res.redirect('/admin/games');
});

// ==================== POST /admin/games/sort ====================
// body: { order: [id1, id2, ...] } — drag-drop sort (JSON POST)
router.post('/sort', rbac.requirePermission('games_manage'), async (req, res) => {
  try {
    const order = req.body.order;
    if (!Array.isArray(order)) return res.status(400).json({ ok: false, error: 'Invalid order' });
    for (let i = 0; i < order.length; i++) {
      await pool.query('UPDATE games SET sort_order = $1 WHERE id = $2', [i, parseInt(order[i])]);
    }
    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_SORT_CHANGED',
      `গেম সর্ট অর্ডার পরিবর্তন করা হয়েছে (${order.length}টি গেম)`,
      req.ip
    );
    res.json({ ok: true });
  } catch (err) {
    console.error('game sort error:', err && err.stack ? err.stack : err);
    res.status(500).json({ ok: false, error: req.t('admin_sort_order_save_failed') });
  }
});

// ==================== PHASE 3 — প্রোভাইডার ব্যবস্থাপনা ====================
//
// এখানে অ্যাডমিন যা করতে পারেন:
//   • কোন প্রোভাইডার কনফিগার করা আছে ও সক্রিয় — দেখা (টগল করার জায়গা .env,
//     কারণ credential ছাড়া "চালু" করার কোনো অর্থ নেই; UI-তে মিথ্যা টগল
//     দেখানোর চেয়ে সত্যিকারের অবস্থা দেখানো ভালো)
//   • "Sync Now" — সাথে সাথে ক্যাটালগ টেনে আনা
//   • শেষ কয়েকটা sync-এর ফলাফল (provider_sync_log)

// ==================== GET /admin/games/providers ====================
// কেন একটা প্রোভাইডার বন্ধ — অ্যাডমিন যেন অনুমান না করে (key/IV/URL কোনটা বাকি)। মান কখনো নয়, শুধু env-এর নাম।
function providerOffReasons(name) {
  try {
    const defs = require('../services/dbGaming/definitions');
    if (!defs.get(name)) return [];
    const { readConfig, configProblems } = require('../services/dbGaming/config');
    const cfg = readConfig(name);
    const out = configProblems(cfg);
    if (!cfg.lobbyEnabled) out.push(`${cfg.envPrefix}_LOBBY_ENABLED=false — delete it to show the game in the lobby`);
    const allow = String(process.env.CASINO_PROVIDERS || '').split(',').map(x => x.trim()).filter(Boolean);
    if (allow.length && !allow.includes(name)) out.push(`CASINO_PROVIDERS does not include ${name}`);
    return out;
  } catch (_) { return []; }
}

router.get('/providers', rbac.requirePermission('games_manage'), async (req, res) => {
  try {
    const registry = require('../services/casinoProviders');
    const { recentLogs } = require('../services/casinoGameSync');

    const enabled = new Set(registry.getEnabledProviders().map(a => a.name));
    const counts = await pool.query(
      `SELECT provider,
              COUNT(*)::int AS total,
              COUNT(*) FILTER (WHERE is_active AND NOT admin_disabled)::int AS live,
              MAX(last_synced_at) AS last_synced
         FROM games WHERE provider IS NOT NULL GROUP BY provider`
    );
    const byProvider = new Map(counts.rows.map(r => [r.provider, r]));

    const providers = registry.visibleAdapters().map(a => {
      const c = byProvider.get(a.name) || { total: 0, live: 0, last_synced: null };
      return {
        name: a.name,
        enabled: enabled.has(a.name),
        problems: enabled.has(a.name) ? [] : providerOffReasons(a.name),
        total: c.total,
        live: c.live,
        lastSynced: c.last_synced
      };
    });

    res.render('admin/gameProviders', {
      providers,
      logs: await recentLogs(20),
      success: req.flash('success'),
      error: req.flash('error'),
      active: 'games'
    });
  } catch (err) {
    console.error('admin game providers error:', err && err.stack ? err.stack : err);
    res.render('admin/gameProviders', {
      loadError: true, providers: [], logs: [],
      success: [], error: [], active: 'games'
    });
  }
});

// ==================== /admin/games/providers/setup ====================
// DB Live / Panda Sports / DB eSports / DB Slots credentials from the admin panel
// (services/providerSettings.js). After saving, every provider that is now fully
// configured is synced at once so its games show up in the lobby.
router.get('/providers/setup', rbac.requirePermission('settings_edit'), (req, res) => {
  const providerSettings = require('../services/providerSettings');
  res.render('admin/gameProviderSetup', {
    providers: providerSettings.view(),
    success: req.flash('success'),
    error: req.flash('error'),
    active: 'games'
  });
});

// গেম প্রোভাইডারের API URL/কী/সাইনিং সিক্রেট — এগুলো বদলালে টাকার কলব্যাক অন্য
// সার্ভারে যেতে পারে বা নকল স্বাক্ষর গ্রহণ হতে পারে। তাই প্রতিবার নতুন 2FA কোড লাগে
// এবং প্রতিটা পরিবর্তন Telegram-এ যায় (কোনো মান নয়, শুধু কোন কী বদলেছে)।
router.post('/providers/setup', rbac.requirePermission('settings_edit'),
  ...require('../middleware/requireAdmin2FA').requireAdmin2FA({ action: 'PROVIDER_SETTINGS_UPDATE', redirectTo: '/admin/games/providers/setup' }),
  async (req, res) => {
  const providerSettings = require('../services/providerSettings');
  try {
    const out = await providerSettings.saveFromForm(req.body || {}, req.session.user.id);
    if (out.errors.length) {
      out.errors.forEach((e) => req.flash('error', e));
      return res.redirect('/admin/games/providers/setup');
    }
    if (!out.changed.length) {
      req.flash('success', 'Nothing changed.');
      return res.redirect('/admin/games/providers/setup');
    }
    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'PROVIDER_SETTINGS_UPDATE', `Provider settings changed: ${out.changed.join(', ')}`, req.ip
    );
    require('../services/telegramNotifications').alertSecurityEvent(req, {
      icon: '🎰', title: 'গেম প্রোভাইডারের সেটিংস/ক্রেডেনশিয়াল বদলানো হয়েছে',
      fields: [['বদলানো কী', out.changed.join(', ')]]
    });

    const { syncAll } = require('../services/casinoGameSync');
    const notes = [];
    for (const id of out.providers) {
      const problems = providerSettings.providerProblems(id);
      if (problems.length) {
        let hidden = 0;
        try { hidden = await require('../services/casinoGameSync').deactivateProvider(id); } catch (_) { /* next sync retries */ }
        try { await require('../services/cache').del('home:casino:popular'); } catch (_) { /* expires soon */ }
        notes.push(`${id}: saved, off — ${problems[0]}${hidden ? ` (${hidden} games hidden)` : ''}`);
        continue;
      }
      try {
        const r = await syncAll(id);
        const res0 = (r.results || [])[0];
        notes.push(res0 && res0.status === 'success'
          ? `${id}: live — ${res0.added} games added, ${res0.updated} updated`
          : `${id}: saved, game sync failed${res0 && res0.error ? ` (${String(res0.error).slice(0, 160)})` : ''}`);
      } catch (e) {
        notes.push(`${id}: saved, game sync failed (${String(e.message).slice(0, 160)})`);
      }
    }
    req.flash('success', `Saved. ${notes.join(' | ')}`);
  } catch (err) {
    console.error('provider setup save error:', err && err.stack ? err.stack : err);
    req.flash('error', publicMessage(err, 'Could not save provider settings'));
  }
  res.redirect('/admin/games/providers/setup');
});

// ==================== POST /admin/games/sync ====================
// ম্যানুয়াল sync। ইচ্ছাকৃতভাবে await করা হয় — অ্যাডমিন বোতাম চাপার পর
// ফলাফল দেখতে চান; ব্যাকগ্রাউন্ডে ছেড়ে দিলে "কিছু হলো কি না" বোঝা যেত না।
// ==================== POST /admin/games/check-popular ====================
// Asks Scorpio for a launch URL for every popular game (services/gameLaunchStatus.js). Games that
// fail drop out of the home page's popular row; the failures and the provider's reason are flashed.
router.post('/check-popular', rbac.requirePermission('games_manage'), async (req, res) => {
  try {
    const out = await require('../services/gameLaunchStatus').checkPopular(req.session.user.id);
    try { await require('../services/cache').del('home:casino:popular'); } catch (_) { /* expires in 60 s anyway */ }
    const fails = out.failed.slice(0, 15).map((f) => `${f.name}${f.studio ? ` (${f.studio})` : ''}: ${f.error}`).join(' | ');
    req.flash(out.failed.length ? 'error' : 'success',
      `Popular games: ${out.checked} checked, ${out.ok} open, ${out.failed.length} failed${fails ? ` — ${fails}` : ''}`);
    await logAdminAction(req.session.user.id, req.session.user.username, 'POPULAR_GAMES_CHECK',
      `checked ${out.checked}, ok ${out.ok}, failed ${out.failed.length}`, req.ip);
  } catch (err) {
    console.error('popular games check error:', err && err.message);
    req.flash('error', `Popular games check failed: ${err.providerMessage || err.message}`);
  }
  res.redirect('/admin/games/providers');
});

router.post('/sync', rbac.requirePermission('games_manage'), async (req, res) => {
  try {
    const { syncAll } = require('../services/casinoGameSync');
    const only = (req.body.provider || '').trim() || undefined;
    const out = await syncAll(only);

    if (out.skipped) {
      req.flash('error', req.t('admin_casino_no_providers'));
    } else {
      // সারাংশটা সংখ্যা ও প্রোভাইডারের নাম — অনুবাদযোগ্য অংশটুকু locale থেকে।
      const summary = out.results
        .map(r => r.status === 'success'
          ? `${r.provider}: +${r.added}/${r.updated}/${r.removed}`
          : `${r.provider}: ${req.t('admin_casino_sync_failed')}`)
        .join(' | ');
      req.flash('success', req.t('admin_casino_sync_summary').replace('{value}', summary));
    }
    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'CASINO_GAME_SYNC', `Manual casino game sync${only ? ` (${only})` : ''}`, req.ip
    );
  } catch (err) {
    console.error('manual casino sync error:', err && err.stack ? err.stack : err);
    req.flash('error', publicMessage(err, req.t('admin_casino_sync_failed')));
  }
  res.redirect('/admin/games/providers');
});

// ==================== POST /admin/games/:id/admin-disabled ====================
// sync কখনো admin_disabled কলামে লেখে না (services/casinoGameSync.js দেখুন),
// তাই অ্যাডমিনের এই সিদ্ধান্ত পরের sync-এ মুছে যায় না।
router.post('/:id/admin-disabled', rbac.requirePermission('games_manage'), async (req, res) => {
  try {
    const id = parseInt(req.params.id, 10);
    if (!Number.isFinite(id)) return res.status(400).json({ ok: false });
    const r = await pool.query(
      `UPDATE games SET admin_disabled = NOT COALESCE(admin_disabled, false)
        WHERE id = $1 RETURNING name, admin_disabled`,
      [id]
    );
    if (!r.rows.length) return res.status(404).json({ ok: false });
    await logAdminAction(
      req.session.user.id, req.session.user.username,
      'GAME_ADMIN_DISABLED_TOGGLED',
      `${r.rows[0].name} -> ${r.rows[0].admin_disabled ? 'disabled' : 'enabled'}`, req.ip
    );
    res.json({ ok: true, adminDisabled: r.rows[0].admin_disabled });
  } catch (err) {
    console.error('admin_disabled toggle error:', err && err.stack ? err.stack : err);
    res.status(500).json({ ok: false });
  }
});

// ==================== POST /admin/games/thumbnails/bulk ====================
// অনেক ছবি (বা Drive থেকে নামানো .zip) একসাথে — ফাইলের নাম দেখে নিজে থেকে সঠিক গেমে বসে।
// যেটা মেলে না সেটা তালিকায় ফেরত আসে; কিছুই অনুমানে বসানো হয় না।
const BULK_MAX_FILES = 60;
const BULK_MAX_ZIP = 60 * 1024 * 1024;
const BULK_MAX_ENTRIES = 400;
const bulkUpload = multer({
  storage: multer.diskStorage({}),
  // browsers send file names as UTF-8 (Chinese names: 龙虎.png); multer's default reads them as latin1
  defParamCharset: 'utf8',
  limits: { fileSize: BULK_MAX_ZIP, files: BULK_MAX_FILES }
});

async function imagesFromUpload(file) {
  const fs = require('fs');
  const buf = await fs.promises.readFile(file.path);
  if (buf.length >= 4 && buf[0] === 0x50 && buf[1] === 0x4b && buf[2] === 0x03 && buf[3] === 0x04) {
    const unzipper = require('unzipper');
    const dir = await unzipper.Open.buffer(buf);
    const out = [];
    for (const e of dir.files.slice(0, BULK_MAX_ENTRIES)) {
      if (e.type !== 'File' || /(^|\/)(__MACOSX|\.)/.test(e.path)) continue;
      if (!/\.(png|jpe?g|webp|gif)$/i.test(e.path)) continue;
      if (e.uncompressedSize > 3 * 1024 * 1024) { out.push({ name: e.path, error: 'too_big' }); continue; }
      out.push({ name: e.path, buffer: await e.buffer() });
    }
    return out;
  }
  if (buf.length > 3 * 1024 * 1024) return [{ name: file.originalname, error: 'too_big' }];
  return [{ name: file.originalname, buffer: buf }];
}

router.post('/thumbnails/bulk', rbac.requirePermission('games_manage'), (req, res, next) => {
  bulkUpload.array('images', BULK_MAX_FILES)(req, res, (err) => {
    if (err) return res.status(400).json({ error: req.t('adg_bulk_too_many') });
    next();
  });
}, async (req, res) => {
  const fs = require('fs');
  const files = req.files || [];
  try {
    if (!files.length) return res.status(400).json({ error: req.t('admin_popup_err_no_file') });
    const mediaStore = require('../services/mediaStore');
    if (!mediaStore.isOwnStore()) return res.status(503).json({ error: req.t('adg_thumb_no_storage') });
    const { matchGame } = require('../services/gameThumbMatch');
    const provider = String(req.body.provider || '').trim();
    const games = (await pool.query(
      `SELECT id, name, slug, provider, provider_game_id FROM games ${provider ? 'WHERE provider = $1' : ''}`,
      provider ? [provider] : []
    )).rows;

    const { imageSize } = require('../services/gameThumbMatch');
    const results = [];
    const byGame = new Map(); // game id → candidate images
    for (const f of files) {
      let images;
      try { images = await imagesFromUpload(f); } catch (_) { results.push({ file: f.originalname, status: 'error' }); continue; }
      for (const img of images) {
        const file = String(img.name).split('/').pop();
        if (img.error) { results.push({ file, status: 'too_big' }); continue; }
        const type = imageType(img.buffer);
        if (!type) { results.push({ file, status: 'not_image' }); continue; }
        if (await require('../services/securityShield').rejectMaliciousUpload(req, img.buffer)) { results.push({ file, status: 'not_image' }); continue; }
        const { game, reason } = matchGame(img.name, games);
        if (!game) { results.push({ file, status: reason === 'ambiguous' ? 'ambiguous' : 'unmatched' }); continue; }
        if (!byGame.has(game.id)) byGame.set(game.id, { game, list: [] });
        byGame.get(game.id).list.push({ file, type, buffer: img.buffer, size: imageSize(img.buffer) });
      }
    }
    // the provider sends a 200×200 icon and a 2560×1440 banner for the same game: the card is
    // 4:3, so keep the image whose shape is closest to that; on a tie (square and 16:9 are
    // equally far) keep the smaller one — the icon, made to be a card
    const CARD = 4 / 3;
    const misfit = (c) => (c.size ? Math.round(Math.abs(Math.log((c.size.w / c.size.h) / CARD)) * 100) : 999);
    const area = (c) => (c.size ? c.size.w * c.size.h : Infinity);
    const better = (c, a) => misfit(c) < misfit(a) || (misfit(c) === misfit(a) && area(c) < area(a));
    for (const { game, list } of byGame.values()) {
      const best = list.reduce((a, c) => (better(c, a) ? c : a), list[0]);
      list.filter((c) => c !== best).forEach((c) => results.push({ file: c.file, status: 'duplicate', game: game.name }));
      try {
        const r = await mediaStore.uploadBuffer(best.buffer, { folder: 'games', contentType: best.type, resourceType: 'image', timeoutMs: 20000 });
        await pool.query('UPDATE games SET thumbnail_url = $2, thumbnail_locked = TRUE WHERE id = $1', [game.id, r.secure_url]);
        results.push({ file: best.file, status: 'ok', game: game.name, provider: game.provider });
      } catch (e) {
        console.error('bulk thumbnail upload error:', e.message);
        results.push({ file: best.file, status: 'error', game: game.name });
      }
    }
    const ok = results.filter((r) => r.status === 'ok').length;
    await logAdminAction(req.session.user.id, req.session.user.username, 'GAME_THUMBNAIL_BULK', `${ok}/${results.length} images${provider ? ' (' + provider + ')' : ''}`, req.ip);
    res.json({ ok, total: results.length, results });
  } catch (err) {
    console.error('bulk thumbnail error:', err.message);
    res.status(500).json({ error: req.t('upload_fail') });
  } finally {
    files.forEach((f) => { if (f.path) fs.promises.unlink(f.path).catch(() => {}); });
  }
});

// ==================== POST /admin/games/:id/thumbnail ====================
// ছবি আপলোড (R2) — fetch দিয়ে আসে, CSRF হেডার csrf-inject.js বসায়। প্রোভাইডার sync পরে এটা বদলায় না।
router.post('/:id/thumbnail', rbac.requirePermission('games_manage'), (req, res, next) => {
  thumbUpload.single('image')(req, res, (err) => {
    if (err) return res.status(400).json({ error: req.t('adg_thumb_too_big') });
    next();
  });
}, async (req, res) => {
  const id = parseInt(req.params.id, 10);
  if (!Number.isInteger(id) || id <= 0 || String(id) !== req.params.id) return res.status(400).json({ error: req.t('admin_invalid_game_id') });
  try {
    if (!req.file) return res.status(400).json({ error: req.t('admin_popup_err_no_file') });
    const type = imageType(req.file.buffer);
    if (!type) return res.status(400).json({ error: req.t('admin_popup_err_not_image') });
    if (await require('../services/securityShield').rejectMaliciousUpload(req, req.file.buffer)) return res.status(400).json({ error: req.t('admin_popup_err_not_image') });
    const mediaStore = require('../services/mediaStore');
    if (!mediaStore.isOwnStore()) return res.status(503).json({ error: req.t('adg_thumb_no_storage') });
    const game = await pool.query('SELECT id, name FROM games WHERE id = $1', [id]);
    if (!game.rows.length) return res.status(404).json({ error: req.t('admin_invalid_game_id') });
    const result = await mediaStore.uploadBuffer(req.file.buffer, { folder: 'games', contentType: type, resourceType: 'image', timeoutMs: 20000 });
    await pool.query('UPDATE games SET thumbnail_url = $2, thumbnail_locked = TRUE WHERE id = $1', [id, result.secure_url]);
    await logAdminAction(req.session.user.id, req.session.user.username, 'GAME_THUMBNAIL', `${game.rows[0].name} (#${id})`, req.ip);
    res.json({ url: result.secure_url });
  } catch (err) {
    console.error('game thumbnail upload error:', err.message);
    res.status(500).json({ error: req.t('upload_fail') });
  }
});

module.exports = router;
