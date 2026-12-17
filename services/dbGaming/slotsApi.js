// services/dbGaming/slotsApi.js
// ---------------------------------------------------------------------------
// DB Slots (DB多寳电子) — request envelope + the calls we make to the platform.
// Source: "DB多寳电子API接入文档-单一钱包" V1.1.9 (+ the transfer-wallet doc for shared rules).
//
// Every request (both directions):
//   POST <path>?agent=<merchant>&timestamp=<unix s>&randno=<10 digits>&sign=<40 chars>
//   Content-Type: text/plain
//   body = Base64( AES-CBC/PKCS5( JSON, key = DB_SLOTS_SECRET_KEY (16 chars), iv = DB_SLOTS_AES_IV ) )
//   sign = MD5(agent + timestamp + secret_key) with 2 random characters inserted at the start,
//          after the 9th and 17th characters and at the end (randno is not signed)
// Answers are plain JSON { code: 1000 = OK, msg, data }. Money is in cents (分).
//
// Calls we make: launchGame (lobby) / launchGameById (one game) — also creates the player,
// gameConfig (game list), queryGameOrders (bet records, ≤ 30 min, same day, ≤ 1 month back).
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const { integrationFetch } = require('../../utils/integrationHttp');

const OK = 1000;
const md5 = (s) => crypto.createHash('md5').update(String(s), 'utf8').digest('hex');
const ALPHA = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';
const noise = () => { const b = crypto.randomBytes(2); return ALPHA[b[0] % ALPHA.length] + ALPHA[b[1] % ALPHA.length]; };

function cipherName(key) {
  const n = Buffer.byteLength(String(key || ''), 'utf8');
  if (![16, 24, 32].includes(n)) throw Object.assign(new Error('DB_SLOTS_SECRET_KEY must be 16 characters'), { code: 'BAD_KEY' });
  return `aes-${n * 8}-cbc`;
}

function encrypt(obj, key, iv) {
  const c = crypto.createCipheriv(cipherName(key), Buffer.from(key, 'utf8'), Buffer.from(iv, 'utf8'));
  return Buffer.concat([c.update(JSON.stringify(obj), 'utf8'), c.final()]).toString('base64');
}

function decrypt(b64, key, iv) {
  const d = crypto.createDecipheriv(cipherName(key), Buffer.from(key, 'utf8'), Buffer.from(iv, 'utf8'));
  return Buffer.concat([d.update(Buffer.from(String(b64).trim(), 'base64')), d.final()]).toString('utf8');
}

/** MD5(agent+timestamp+key) with the doc's interference characters (40 chars). */
function makeSign(agent, timestamp, key, fill = noise) {
  const h = md5(`${agent}${timestamp}${key}`);
  return `${fill()}${h.slice(0, 9)}${fill()}${h.slice(9, 17)}${fill()}${h.slice(17)}${fill()}`;
}

/** Strip the interference characters and compare with MD5(agent+timestamp+key). */
function verifySign(agent, timestamp, key, sign) {
  const s = String(sign || '');
  if (s.length !== 40) return false;
  const got = (s.slice(2, 11) + s.slice(13, 21) + s.slice(23, 38)).toLowerCase();
  const want = md5(`${agent}${timestamp}${key}`);
  return got.length === 32 && crypto.timingSafeEqual(Buffer.from(got), Buffer.from(want));
}

const randno = () => String(1000000000 + crypto.randomInt(0, 8999999999));

function parseBigJson(text) {
  return JSON.parse(String(text).replace(/([:\[,]\s*)(-?\d{16,})(?=\s*[,}\]])/g, '$1"$2"'));
}

function urlFor(base, path, cfg, now = Date.now()) {
  const timestamp = Math.floor(now / 1000);
  const qs = new URLSearchParams({ agent: cfg.merchantCode, timestamp: String(timestamp), randno: randno(), sign: makeSign(cfg.merchantCode, timestamp, cfg.secretKey) });
  return `${base}${path}?${qs.toString()}`;
}

class SlotsApiError extends Error {
  constructor(code, message) { super(`DB Slots ${code}: ${message}`); this.code = String(code); this.providerMessage = message; }
}

/** POST one call; returns data on code 1000, throws SlotsApiError otherwise. */
async function call(cfg, path, body, { base, fetchImpl, records = false } = {}) {
  const url = urlFor(base || cfg.apiUrl, path, cfg);
  const opts = { method: 'POST', headers: { 'Content-Type': 'text/plain', Accept: 'application/json' }, body: body === undefined ? '' : encrypt(body, cfg.secretKey, cfg.aesIv) };
  const res = fetchImpl ? await fetchImpl(url, opts) : await integrationFetch(records ? `casino:${cfg.id}:records` : `casino:${cfg.id}`, url, opts, { timeoutMs: cfg.timeoutMs });
  const text = await res.text();
  if (!res.ok) throw new SlotsApiError(`HTTP_${res.status}`, text.slice(0, 200));
  let json;
  try { json = parseBigJson(text); } catch (_) {
    // the platform may answer in the same AES envelope as the request
    try { json = parseBigJson(decrypt(text, cfg.secretKey, cfg.aesIv)); } catch (__) { throw new SlotsApiError('BAD_RESPONSE', text.slice(0, 200)); }
  }
  if (Number(json.code) !== OK) throw new SlotsApiError(json.code, json.msg || 'error');
  return json.data;
}

/** deviceType: 0 windows, 1 mac, 2 ios, 3 android, 4 unknown */
function deviceType({ isMobile, userAgent } = {}) {
  const ua = String(userAgent || '');
  if (/iPhone|iPad|iPod/i.test(ua)) return 2;
  if (/Android/i.test(ua)) return 3;
  if (/Macintosh|Mac OS X/i.test(ua) && !isMobile) return 1;
  if (isMobile) return 3;
  return 0;
}

/**
 * Open a game (gameId) or the lobby (no gameId / "lobby"). Creates the player if needed.
 * @returns {Promise<string>} game URL
 */
async function launch(cfg, { memberId, password, ip, gameId, isMobile, userAgent }, o = {}) {
  const body = {
    memberId: String(memberId),
    memberName: String(memberId),
    memberPwd: md5(String(password)),         // doc: MD5-processed, fixed 32 characters
    deviceType: deviceType({ isMobile, userAgent }),
    memberIp: String(ip || '127.0.0.1').replace(/^::ffff:/, '')
  };
  const one = gameId && String(gameId) !== 'lobby';
  if (one) body.gameId = Number(gameId);
  const data = await call(cfg, one ? '/launchGameById' : '/launchGame', body, o);
  if (typeof data !== 'string' || !/^https?:\/\//.test(data)) throw new SlotsApiError('BAD_RESPONSE', 'no game URL');
  return data;
}

/** Game list (status 1 = on, 2 = off). */
async function gameConfig(cfg, o = {}) {
  const data = await call(cfg, '/gameConfig', undefined, o);
  return { games: Array.isArray(data && data.games) ? data.games : [], types: Array.isArray(data && data.types) ? data.types : [] };
}

/** One page of bet records (window ≤ 30 min, same day). */
async function queryGameOrders(cfg, { beginTime, endTime, pageNum = 1, pageSize = 1000, lang = 'EN' }, o = {}) {
  const data = await call(cfg, '/queryGameOrders', { beginTime, endTime, pageNum, pageSize, lang }, { base: cfg.dataUrl, records: true, ...o });
  return { list: Array.isArray(data && data.list) ? data.list : [], total: Number(data && data.total) || 0 };
}

module.exports = {
  OK, encrypt, decrypt, makeSign, verifySign, parseBigJson, deviceType, call, launch, gameConfig, queryGameOrders, SlotsApiError, md5
};
