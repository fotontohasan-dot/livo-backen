// services/mediaStore.js
// ---------------------------------------------------------------------------
// One place for every uploaded/generated file (chat attachments, KYC documents,
// support-report proofs, promo-popup images, game thumbnails, ticket QR codes).
//
// Backend, in this order:
//   1. Cloudflare R2 (S3-compatible) when R2_ACCOUNT_ID + R2_ACCESS_KEY_ID +
//      R2_SECRET_ACCESS_KEY + R2_BUCKET are set. The bucket stays PRIVATE: files are
//      served by our own route /media/<key> (routes/media.js), same origin, so the CSP
//      needs no new host and chat/KYC files can require a logged-in user.
//   2. Cloudinary (the old setup) when CLOUDINARY_* are set and R2 is not.
//
// The Cloudinary account was closed by Cloudinary (Dec 2026: "policy violation", all
// assets removed), which is why R2 exists. Results keep Cloudinary's shape
// ({ secure_url, public_id }) so the call sites stay small.
//
// Keys: <folder>/<yyyy>/<random>.<ext>, or <folder>/<safe id>.<ext> when a caller gives a
// stable id (ticket code, game id). public_id for R2 files is "r2:<key>".
// ---------------------------------------------------------------------------

const crypto = require('crypto');
const aws4 = require('aws4');

const FOLDERS = ['chat', 'support-reports', 'popups', 'games', 'tickets'];
// folders whose files only a logged-in user may fetch (payment proofs, KYC documents)
const PRIVATE_FOLDERS = ['chat', 'support-reports'];

const EXT_BY_TYPE = {
  'image/jpeg': 'jpg', 'image/png': 'png', 'image/webp': 'webp', 'image/gif': 'gif', 'image/svg+xml': 'svg',
  'video/mp4': 'mp4', 'video/quicktime': 'mov', 'video/webm': 'webm'
};
const TYPE_BY_EXT = Object.fromEntries(Object.entries(EXT_BY_TYPE).map(([t, e]) => [e, t]));
TYPE_BY_EXT.jpeg = 'image/jpeg';

const KEY_RE = /^(chat|support-reports|popups|games|tickets)\/(?:\d{4}\/)?[A-Za-z0-9][A-Za-z0-9_-]{0,120}\.(jpg|png|webp|gif|mp4|mov|webm)$/;
const MAX_REMOTE_BYTES = 5 * 1024 * 1024;

// ==================== config ====================

function r2Config(env = process.env) {
  const c = {
    accountId: String(env.R2_ACCOUNT_ID || '').trim(),
    accessKeyId: String(env.R2_ACCESS_KEY_ID || '').trim(),
    secretAccessKey: String(env.R2_SECRET_ACCESS_KEY || '').trim(),
    bucket: String(env.R2_BUCKET || '').trim(),
    // tests / other S3-compatible stores
    endpoint: String(env.R2_ENDPOINT || '').trim().replace(/\/+$/, '')
  };
  if (!c.endpoint && c.accountId) c.endpoint = `https://${c.accountId}.r2.cloudflarestorage.com`;
  return c;
}

function isR2Configured(env = process.env) {
  const c = r2Config(env);
  return !!(c.endpoint && c.accessKeyId && c.secretAccessKey && c.bucket);
}

function isCloudinaryConfigured(env = process.env) {
  return !!(env.CLOUDINARY_CLOUD_NAME && env.CLOUDINARY_API_KEY && env.CLOUDINARY_API_SECRET);
}

function backend(env = process.env) {
  if (isR2Configured(env)) return 'r2';
  if (isCloudinaryConfigured(env)) return 'cloudinary';
  return null;
}

const isConfigured = (env = process.env) => backend(env) !== null;

function record(ok, err, name = 'r2') {
  try { require('./integrationStatus').recordIntegrationResult(name, ok, err && err.message); } catch (_) { /* status is best effort */ }
}

// ==================== keys & urls ====================

const safeId = (s) => String(s || '').replace(/[^A-Za-z0-9_-]/g, '_').replace(/^[_-]+/, '').slice(0, 100);

function newKey(folder, ext, id) {
  if (!FOLDERS.includes(folder)) throw new Error(`unknown media folder "${folder}"`);
  const e = String(ext || '').toLowerCase() === 'jpeg' ? 'jpg' : String(ext || '').toLowerCase();
  if (!TYPE_BY_EXT[e]) throw new Error(`unsupported media type ".${ext}"`);
  const sid = id ? safeId(id) : '';
  if (sid) return `${folder}/${sid}.${e}`;
  return `${folder}/${new Date().getUTCFullYear()}/${crypto.randomUUID()}.${e}`;
}

const isValidKey = (key) => typeof key === 'string' && KEY_RE.test(key);
const urlForKey = (key) => `/media/${key}`;

/** "/media/<key>" (or an absolute URL on our own site) → key, else null. */
function keyFromUrl(url) {
  if (typeof url !== 'string' || !url) return null;
  let path = url;
  if (/^https?:\/\//i.test(url)) {
    try { path = new URL(url).pathname; } catch (_) { return null; }
  }
  if (!path.startsWith('/media/')) return null;
  const key = path.slice('/media/'.length);
  return isValidKey(key) ? key : null;
}

const folderOf = (key) => String(key).split('/')[0];
const isPrivateKey = (key) => PRIVATE_FOLDERS.includes(folderOf(key));
function mimeOf(t) {
  const v = String(t || '').toLowerCase().trim();
  if (v.includes('/')) return v;
  return TYPE_BY_EXT[v === 'jpeg' ? 'jpg' : v] || v;
}

const contentTypeOf = (key) => TYPE_BY_EXT[String(key).split('.').pop()] || 'application/octet-stream';

// ==================== R2 (S3 API, SigV4 via aws4) ====================

function objectUrl(c, key) {
  return `${c.endpoint}/${encodeURIComponent(c.bucket)}/${key.split('/').map(encodeURIComponent).join('/')}`;
}

function signed(c, method, key, { headers = {}, body } = {}) {
  const u = new URL(objectUrl(c, key));
  const opts = {
    host: u.host, path: u.pathname, method, service: 's3', region: 'auto',
    headers: { ...headers }, body
  };
  aws4.sign(opts, { accessKeyId: c.accessKeyId, secretAccessKey: c.secretAccessKey });
  // fetch sets Host itself (same value that was signed); passing it explicitly is refused
  const sendHeaders = { ...opts.headers };
  delete sendHeaders.Host; delete sendHeaders.host;
  return { url: u.href, headers: sendHeaders };
}

async function r2Fetch(method, key, { headers, body, timeoutMs = 20000 } = {}) {
  const c = r2Config();
  const req = signed(c, method, key, { headers, body });
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    return await fetch(req.url, { method, headers: req.headers, body, signal: ctrl.signal });
  } finally {
    clearTimeout(timer);
  }
}

async function r2Put(key, buffer, contentType, o = {}) {
  const res = await r2Fetch('PUT', key, {
    headers: { 'Content-Type': contentType, 'x-amz-content-sha256': crypto.createHash('sha256').update(buffer).digest('hex') },
    body: buffer, timeoutMs: o.timeoutMs
  });
  if (!res.ok) {
    const text = await res.text().catch(() => '');
    throw new Error(`R2 PUT ${res.status}: ${text.slice(0, 200)}`);
  }
}

/** Raw R2 GET (range passes through). The caller streams res.body. */
async function getObject(key, { range } = {}) {
  if (!isValidKey(key)) throw new Error('invalid media key');
  const headers = { 'x-amz-content-sha256': 'UNSIGNED-PAYLOAD' };
  if (range) headers.Range = range;
  return r2Fetch('GET', key, { headers, timeoutMs: 30000 });
}

async function r2Delete(key) {
  const res = await r2Fetch('DELETE', key, { headers: { 'x-amz-content-sha256': 'UNSIGNED-PAYLOAD' } });
  if (!res.ok && res.status !== 404) throw new Error(`R2 DELETE ${res.status}`);
}

// ==================== Cloudinary (legacy) ====================

function cloudinaryClient() {
  const cloudinary = require('cloudinary').v2;
  cloudinary.config({
    cloud_name: process.env.CLOUDINARY_CLOUD_NAME,
    api_key: process.env.CLOUDINARY_API_KEY,
    api_secret: process.env.CLOUDINARY_API_SECRET
  });
  return cloudinary;
}

// ==================== public API ====================

/**
 * Upload bytes we already hold (multer memory storage).
 * @param {Buffer} buffer
 * @param {{ folder: string, contentType: string, resourceType?: 'image'|'video', timeoutMs?: number }} o
 * @returns {Promise<{ secure_url: string, public_id: string }>}
 */
async function uploadBuffer(buffer, o) {
  // R2 when configured; otherwise the legacy Cloudinary path exactly as before (it always tried)
  if (isR2Configured()) {
    // callers pass a MIME type ('image/png') or a bare type from byte sniffing ('png', 'jpeg')
    const contentType = mimeOf(o.contentType);
    const ext = EXT_BY_TYPE[contentType];
    const key = newKey(o.folder, ext);
    try {
      await r2Put(key, buffer, contentType, o);
      record(true);
    } catch (err) { record(false, err); throw err; }
    return { secure_url: urlForKey(key), public_id: `r2:${key}` };
  }
  const cloudinary = cloudinaryClient();
  return new Promise((resolve, reject) => {
    const stream = cloudinary.uploader.upload_stream(
      { folder: `bet420/${o.folder}`, resource_type: o.resourceType || 'image', timeout: o.timeoutMs || 20000 },
      (error, result) => { record(!error, error, 'cloudinary'); return error ? reject(error) : resolve(result); }
    );
    stream.end(buffer);
  });
}

function parseDataUrl(s) {
  const m = /^data:([a-z0-9.+/-]+);base64,(.+)$/i.exec(String(s));
  return m ? { contentType: m[1].toLowerCase(), buffer: Buffer.from(m[2], 'base64') } : null;
}

/**
 * Store an image we do not hold yet: a data: URL (ticket QR) or a remote https URL
 * (provider game thumbnail). Returns our URL, or null when nothing is configured.
 * Throws on failure (callers keep their fallback).
 */
async function uploadRemote(source, { folder, id } = {}) {
  if (!isR2Configured()) {
    // legacy rule of the old call sites: Cloudinary only with a cloud name + API key
    if (!(process.env.CLOUDINARY_CLOUD_NAME && process.env.CLOUDINARY_API_KEY)) return null;
    const cloudinary = cloudinaryClient();
    const res = await require('../utils/integrationHttp').integrationCall('cloudinary', () => cloudinary.uploader.upload(source, {
      folder: `bet420/${folder}`, ...(id ? { public_id: id, overwrite: false } : {}), resource_type: 'image'
    }), { breaker: false });
    return res.secure_url || null;
  }
  let buffer; let contentType;
  const data = parseDataUrl(source);
  if (data) ({ buffer, contentType } = data);
  else {
    if (!/^https:\/\//i.test(String(source))) throw new Error('only https sources are fetched');
    const { fetchWithTimeout } = require('../utils/httpClient');
    const res = await fetchWithTimeout(source, {}, 15000);
    if (!res.ok) throw new Error(`source HTTP ${res.status}`);
    contentType = String(res.headers.get('content-type') || '').split(';')[0].trim().toLowerCase();
    const len = Number(res.headers.get('content-length') || 0);
    if (len > MAX_REMOTE_BYTES) throw new Error('source too large');
    buffer = Buffer.from(await res.arrayBuffer());
  }
  if (buffer.length > MAX_REMOTE_BYTES) throw new Error('source too large');
  if (!/^image\/(jpeg|png|webp|gif)$/.test(contentType)) throw new Error(`not an image (${contentType || 'unknown'})`);
  const key = newKey(folder, EXT_BY_TYPE[contentType], id);
  try {
    await r2Put(key, buffer, contentType);
    record(true);
  } catch (err) { record(false, err); throw err; }
  return urlForKey(key);
}

/** Delete by public_id ("r2:<key>" or a Cloudinary public id). Never throws. */
async function destroy(publicId, resourceType = 'image') {
  if (!publicId) return;
  try {
    if (String(publicId).startsWith('r2:')) {
      const key = String(publicId).slice(3);
      if (isValidKey(key) && isR2Configured()) await r2Delete(key);
      return;
    }
    // legacy Cloudinary id: same call the old code always made
    await cloudinaryClient().uploader.destroy(publicId, { resource_type: resourceType });
  } catch (e) {
    console.error('[media] delete failed:', e.message);
  }
}

module.exports = {
  FOLDERS, PRIVATE_FOLDERS,
  mimeOf,
  r2Config, isR2Configured, isCloudinaryConfigured, backend, isConfigured,
  newKey, isValidKey, urlForKey, keyFromUrl, isPrivateKey, contentTypeOf,
  uploadBuffer, uploadRemote, destroy, getObject, parseDataUrl
};
