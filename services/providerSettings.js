// services/providerSettings.js
// ---------------------------------------------------------------------------
// Game-provider credentials entered in the admin panel (/admin/games/providers/setup).
//
// The DB Live / Panda Sports / DB eSports / DB Slots code reads its settings from
// process.env (services/liveCasinoService.js, services/dbGaming/config.js). Until now
// those could only be set on the hosting dashboard. This module stores the same keys
// in the `provider_settings` table and copies them into process.env, so an admin can
// switch a provider on (and its games appear in the lobby) without a redeploy.
//
// Rules
//  * Only the keys listed in PROVIDERS below can be stored (whitelist) — the admin
//    form can never set arbitrary environment variables.
//  * A value saved in the admin panel wins over the server environment. Deleting it
//    restores the original environment value.
//  * Secrets (keys) are encrypted at rest with utils/secretBox (AES-256-GCM) and are
//    never sent back to the browser — only "set / not set" and the last 4 characters.
//  * Every process (web + worker) reloads the table every REFRESH_MS, so a change
//    made on one instance reaches the others within a minute.
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const secretBox = require('../utils/secretBox');

const REFRESH_MS = 60 * 1000;
const MAX_LEN = 4000;

const SIGN_MODES = ['slots-aes', 'md5-sorted-inline', 'md5-double', 'md5-sorted-key', 'md5-sorted-concat', 'md5-values', 'md5-json', 'hmac-sha256-sorted', 'aes-md5-envelope'];

// `suggested` = values from the DB 260908 whitelisting email (test environment).
// They are only offered by the "Fill from DB 260908" button; nothing is saved
// until the admin presses Save.
const PROVIDERS = [
  {
    id: 'db-live',
    adapter: 'db-live',
    label: 'DB Live Casino',
    note: 'Single wallet: register the callback URL below in the DB Live back office. Merchant GL6H8A runs in BDT (rate empty). Callbacks are accepted only from DB Live\'s 4 outbound IPs (DB_LIVE_ALLOWED_IPS, built-in defaults).',
    fields: [
      { key: 'DB_LIVE_API_URL', label: 'API URL', type: 'url', suggested: 'https://api.obothapi.com' },
      { key: 'DB_LIVE_DATA_URL', label: 'Data API URL', type: 'url', suggested: 'https://api-data.obothapi.com' },
      { key: 'DB_LIVE_MERCHANT_CODE', label: 'Merchant code', suggested: 'GL6H8A' },
      { key: 'DB_LIVE_SECRET_KEY', label: 'AES secret key', secret: true },
      { key: 'DB_LIVE_MD5_KEY', label: 'MD5 key', secret: true },
      { key: 'DB_LIVE_CURRENCY', label: 'Merchant currency', suggested: 'BDT', hint: 'BDT, CNY, LGC …' },
      { key: 'DB_LIVE_RATE', label: 'Rate (provider units per 1 BDT)', type: 'number', hint: 'Empty when the currency is BDT' },
      { key: 'DB_LIVE_WALLET_MODE', label: 'Wallet mode', options: ['transfer', 'single'], suggested: 'single' },
      { key: 'DB_LIVE_CALLBACK_IPS', label: 'Callback IPs allowed (comma separated)', hint: 'Extra check only — empty is fine. The main IP whitelist is DB_LIVE_ALLOWED_IPS (default: DB Live\'s 4 IPs)' },
      { key: 'DB_LIVE_RETURN_URL', label: 'Return URL', type: 'url', suggested: 'https://bet420.net/games?from=db-live' },
      { key: 'DB_LIVE_LOBBY_ENABLED', label: 'Show in casino lobby', options: ['true', 'false'], suggested: 'true' }
    ]
  },
  {
    id: 'panda-sports',
    adapter: 'panda-sports',
    label: 'Panda Sports',
    note: 'Use the SUB-merchant code. The channel partner code V266 is refused.',
    fields: [
      { key: 'PANDA_SPORTS_API_URL', label: 'API URL', type: 'url', suggested: 'https://sandbox-gateway.dbsporxxxw1box.com' },
      { key: 'PANDA_SPORTS_MERCHANT_CODE', label: 'Sub-merchant code' },
      { key: 'PANDA_SPORTS_MD5_KEY', label: 'MD5 key (md5Key)', secret: true },
      { key: 'PANDA_SPORTS_SECRET_KEY', label: 'Secret key (only if no MD5 key)', secret: true },
      { key: 'PANDA_SPORTS_CURRENCY', label: 'Currency', suggested: 'BDT' },
      { key: 'PANDA_SPORTS_RATE', label: 'Rate (provider units per 1 BDT)', type: 'number', hint: 'Empty when the currency is BDT' },
      { key: 'PANDA_SPORTS_SIGN_MODE', label: 'Sign mode', options: SIGN_MODES },
      { key: 'PANDA_SPORTS_LOBBY_ENABLED', label: 'Show in lobby', options: ['true', 'false'], suggested: 'true' }
    ]
  },
  {
    id: 'db-esports',
    adapter: 'db-esports',
    label: 'DB eSports',
    note: 'Account test260908Livo.',
    fields: [
      { key: 'DB_ESPORTS_API_URL', label: 'API URL', type: 'url', suggested: 'https://jddemoapi.merchantapi07.com' },
      { key: 'DB_ESPORTS_DATA_URL', label: 'Pull (data) URL', type: 'url', suggested: 'https://jddemopull.merchantapi07.com' },
      { key: 'DB_ESPORTS_MERCHANT_CODE', label: 'Merchant ID', suggested: '1790018173194' },
      { key: 'DB_ESPORTS_SECRET_KEY', label: 'Secret key', secret: true },
      { key: 'DB_ESPORTS_CURRENCY', label: 'Currency', suggested: 'BDT' },
      { key: 'DB_ESPORTS_RATE', label: 'Rate (provider units per 1 BDT)', type: 'number', hint: 'Empty when the currency is BDT' },
      { key: 'DB_ESPORTS_SIGN_MODE', label: 'Sign mode', options: SIGN_MODES },
      { key: 'DB_ESPORTS_LOBBY_ENABLED', label: 'Show in lobby', options: ['true', 'false'], suggested: 'true' }
    ]
  },
  {
    id: 'db-slots',
    adapter: 'db-slots',
    label: 'DB Duobao Electronics (Slots)',
    note: 'Sub-platform Livo_DZ_BDT. The key is visible once DB enables "key view" for j1ualxpr-admin.',
    fields: [
      { key: 'DB_SLOTS_API_URL', label: 'OpenAPI URL', type: 'url', suggested: 'https://dyuat-eg-openapi.666789.site' },
      { key: 'DB_SLOTS_DATA_URL', label: 'Bet info URL', type: 'url', suggested: 'https://dyuat-eg-betinfo.666789.site' },
      { key: 'DB_SLOTS_MERCHANT_CODE', label: 'Merchant code', suggested: 'j1ualxpr249qby3l1x' },
      { key: 'DB_SLOTS_SECRET_KEY', label: 'Secret key', secret: true },
      { key: 'DB_SLOTS_AES_IV', label: 'AES IV (16 characters)', secret: true, hint: 'Given by the platform together with the key' },
      { key: 'DB_SLOTS_CURRENCY', label: 'Currency', suggested: 'BDT' },
      { key: 'DB_SLOTS_RATE', label: 'Rate (provider units per 1 BDT)', type: 'number', hint: 'Empty when the currency is BDT' },
      { key: 'DB_SLOTS_SIGN_MODE', label: 'Sign mode', options: SIGN_MODES },
      { key: 'DB_SLOTS_GAMES', label: 'Game list JSON (optional)', type: 'textarea', hint: 'Only if the game-list API is not available' },
      { key: 'DB_SLOTS_LOBBY_ENABLED', label: 'Show in lobby', options: ['true', 'false'], suggested: 'true' }
    ]
  },
  {
    id: 'scorpio',
    adapter: 'scorpio',
    label: 'Scorpio Play (Plexaris)',
    note: 'Seamless wallet. In the Scorpio back office → Settings: Callback URL = the URL below, Allowed IP = our proxy IP. Then run all tests on the "API/Callback API Testing" page.',
    fields: [
      { key: 'SCORPIO_API_URL', label: 'API URL (without /v1)', type: 'url' },
      { key: 'SCORPIO_API_TOKEN', label: 'API token', secret: true },
      { key: 'SCORPIO_CURRENCY', label: 'Currency', suggested: 'BDT' },
      { key: 'SCORPIO_LANG', label: 'Game language', suggested: 'en' },
      { key: 'SCORPIO_RTP', label: 'RTP (0 = back-office setting)', hint: '0 or 75–99' },
      { key: 'SCORPIO_PROVIDER_IDS', label: 'Only these studio IDs (comma separated)', hint: 'Empty = every active studio' },
      { key: 'SCORPIO_CALLBACK_IPS', label: 'Callback IPs allowed (comma separated)', hint: 'Empty = any (signature is always checked)' },
      { key: 'SCORPIO_LAUNCH_MODE', label: 'Open games', options: ['redirect', 'iframe'], suggested: 'redirect' },
      { key: 'SCORPIO_LOBBY_ENABLED', label: 'Show in lobby', options: ['true', 'false'], suggested: 'true' }
    ]
  }
];

const FIELD_BY_KEY = new Map();
for (const p of PROVIDERS) for (const f of p.fields) FIELD_BY_KEY.set(f.key, { ...f, provider: p.id });
const MANAGED_KEYS = [...FIELD_BY_KEY.keys()];

// Environment as it was before any admin value was applied — used to restore a key
// when its admin value is deleted, and to show "from server env" in the form.
const ORIGINAL_ENV = {};
for (const k of MANAGED_KEYS) ORIGINAL_ENV[k] = process.env[k];

let stored = new Map();          // key -> { value (plain), isSecret, updatedAt }
let undecryptable = new Set();   // saved keys that no configured encryption key opens
let lastLoad = 0;
let timer = null;

function reloadProviderConfigs() {
  try { require('./liveCasinoService').reloadConfig(); } catch (e) { console.warn('[providerSettings] DB Live reload failed:', e.message); }
}

/** Copy stored values into process.env (and restore originals for keys without one). */
function applyToEnv() {
  for (const k of MANAGED_KEYS) {
    if (stored.has(k)) process.env[k] = stored.get(k).value;
    else if (ORIGINAL_ENV[k] === undefined) delete process.env[k];
    else process.env[k] = ORIGINAL_ENV[k];
  }
  reloadProviderConfigs();
}

/** Read the table and apply it. Never throws (a missing table just means "nothing saved"). */
async function load() {
  try {
    const r = await pool.query('SELECT env_key, value, is_secret, updated_at FROM provider_settings');
    const next = new Map();
    const bad = new Set();
    for (const row of r.rows) {
      if (!FIELD_BY_KEY.has(row.env_key)) continue;
      const value = row.is_secret ? secretBox.decrypt(row.value) : row.value;
      if (value === null || value === undefined) {
        bad.add(row.env_key);
        console.error(`[providerSettings] ${row.env_key} could not be decrypted (encryption key changed?) — using server env`);
        continue;
      }
      next.set(row.env_key, { value, isSecret: row.is_secret, updatedAt: row.updated_at });
    }
    stored = next;
    undecryptable = bad;
    lastLoad = Date.now();
    applyToEnv();
    return { ok: true, count: stored.size };
  } catch (e) {
    if (e && e.code !== '42P01') console.error('[providerSettings] load failed:', e.message);
    return { ok: false, error: e.message };
  }
}

function startAutoRefresh(ms = REFRESH_MS) {
  if (timer) return;
  timer = setInterval(() => { load().catch(() => {}); }, ms);
  if (timer.unref) timer.unref();
}
function stopAutoRefresh() { if (timer) { clearInterval(timer); timer = null; } }

function mask(v) {
  const s = String(v || '');
  if (!s) return '';
  return s.length <= 6 ? '••••' : `••••${s.slice(-4)}`;
}

function validate(field, value) {
  if (value.length > MAX_LEN) return `${field.label}: too long`;
  if (field.type !== 'textarea' && /[\r\n]/.test(value)) return `${field.label}: must be one line`;
  if (field.type === 'url' && !/^https?:\/\/[^\s]+$/i.test(value)) return `${field.label}: must start with http:// or https://`;
  if (field.type === 'number' && !(Number.isFinite(Number(value)) && Number(value) > 0)) return `${field.label}: must be a positive number`;
  if (field.options && !field.options.includes(value)) return `${field.label}: must be one of ${field.options.join(', ')}`;
  if (field.type === 'textarea' && value) { try { JSON.parse(value); } catch (_) { if (value !== 'none') return `${field.label}: must be valid JSON`; } }
  return null;
}

/**
 * Save the admin form.
 * @param {object} body   form fields: `f__<KEY>` = value, `clear__<KEY>` = "1" to delete
 * @param {number} adminId
 * @returns {{ errors: string[], changed: string[], providers: string[] }}
 */
async function saveFromForm(body, adminId) {
  const errors = [];
  const upserts = [];
  const deletes = [];

  for (const [key, field] of FIELD_BY_KEY) {
    const has = Object.prototype.hasOwnProperty.call(body, `f__${key}`);
    const clear = String(body[`clear__${key}`] || '') === '1';
    if (!has && !clear) continue;
    const raw = has ? String(body[`f__${key}`] ?? '') : '';
    const value = raw.trim();

    if (clear) { if (stored.has(key) || undecryptable.has(key)) deletes.push(key); continue; }
    if (value === '') {
      // Empty secret = keep the current one. Empty normal field = remove the admin value.
      if (!field.secret && stored.has(key)) deletes.push(key);
      continue;
    }
    const err = validate(field, value);
    if (err) { errors.push(err); continue; }
    if (stored.has(key) && stored.get(key).value === value) continue;
    // Same as the server env and nothing saved yet → nothing to store.
    if (!stored.has(key) && !field.secret && String(ORIGINAL_ENV[key] ?? '').trim() === value) continue;
    upserts.push({ key, value, secret: !!field.secret });
  }

  if (upserts.some((u) => u.secret) && !secretBox.isAvailable()) {
    errors.push('No encryption key on the server (SETTINGS_ENCRYPTION_KEY or SESSION_SECRET) — secrets cannot be saved.');
  }
  if (errors.length) return { errors, changed: [], providers: [] };

  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    for (const u of upserts) {
      await client.query(
        `INSERT INTO provider_settings (env_key, value, is_secret, updated_by, updated_at)
         VALUES ($1, $2, $3, $4, NOW())
         ON CONFLICT (env_key) DO UPDATE SET value = EXCLUDED.value, is_secret = EXCLUDED.is_secret,
                                             updated_by = EXCLUDED.updated_by, updated_at = NOW()`,
        [u.key, u.secret ? secretBox.encrypt(u.value) : u.value, u.secret, adminId || null]
      );
    }
    // Saved secrets written under an older key move to the current one on any save.
    const secrets = await client.query('SELECT env_key, value FROM provider_settings WHERE is_secret = true FOR UPDATE');
    for (const row of secrets.rows) {
      const box = secretBox.open(row.value);
      if (box.value === null || box.current) continue;
      await client.query('UPDATE provider_settings SET value = $2 WHERE env_key = $1', [row.env_key, secretBox.encrypt(box.value)]);
    }
    if (deletes.length) await client.query('DELETE FROM provider_settings WHERE env_key = ANY($1)', [deletes]);
    await client.query('COMMIT');
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }

  await load();
  const changed = [...upserts.map((u) => u.key), ...deletes];
  const providers = [...new Set(changed.map((k) => FIELD_BY_KEY.get(k).provider))];
  return { errors: [], changed, providers };
}

/** Problems that keep a provider switched off (empty = it will show in the lobby). */
function providerProblems(id) {
  try {
    if (id === 'db-live') return require('./liveCasinoService').configProblems();
    if (id === 'scorpio') return require('./scorpio/config').configProblems();
    const c = require('./dbGaming/config');
    return c.configProblems(c.readConfig(id));
  } catch (e) { return [e.message]; }
}

/** Data for the admin form — secrets are masked, never returned in clear. */
function view() {
  let base = '';
  try { base = String(require('../utils/publicUrl').getBaseUrl()).replace(/\/+$/, ''); } catch (_) {}
  return PROVIDERS.map((p) => ({
    id: p.id,
    adapter: p.adapter,
    label: p.label,
    note: p.note,
    problems: providerProblems(p.id),
    callbackUrl: p.id === 'db-live' ? `${base || 'https://bet420.net'}/wallet-callback/db-live`
      : p.id === 'scorpio' ? `${base || 'https://bet420.net'}/wallet-callback/plexaris` : null,
    healthUrl: p.id === 'db-live' ? '/api/admin/db-live/health'
      : p.id === 'scorpio' ? '/api/admin/scorpio/health' : `/api/admin/db-gaming/${p.id}/health`,
    fields: p.fields.map((f) => {
      const s = stored.get(f.key);
      const envVal = ORIGINAL_ENV[f.key];
      const source = s ? 'admin' : (envVal !== undefined && String(envVal).trim() !== '' ? 'env' : 'none');
      const current = s ? s.value : (envVal || '');
      return {
        key: f.key,
        label: f.label,
        hint: f.hint || '',
        type: f.type || 'text',
        options: f.options || null,
        secret: !!f.secret,
        suggested: f.suggested || '',
        source,
        // saved secrets only: 'ok' | 'unreadable' (must be typed again); null = nothing saved here
        keyStatus: !f.secret ? null : undecryptable.has(f.key) ? 'unreadable' : s ? 'ok' : null,
        value: f.secret ? '' : current,
        masked: f.secret ? mask(current) : '',
        updatedAt: s ? s.updatedAt : null
      };
    })
  }));
}

module.exports = {
  PROVIDERS, MANAGED_KEYS, load, startAutoRefresh, stopAutoRefresh, saveFromForm, view, providerProblems,
  _internals: { applyToEnv, validate, mask, ORIGINAL_ENV, get stored() { return stored; }, get lastLoad() { return lastLoad; } }
};
