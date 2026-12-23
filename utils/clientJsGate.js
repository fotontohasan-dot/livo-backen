// utils/clientJsGate.js
// ---------------------------------------------------------------------------
// প্রোডাকশনে ব্রাউজারের JS শুধু বিল্ড করা কপি (scripts/buildClientJs.js) থেকে যায়, public/-এর সোর্স কখনো নয়।
//   • বিল্ড না থাকলে বা কোনো ফাইল কম থাকলে সার্ভার চালু হয় না (assertClientBuild, server.js)।
//   • চলার সময় বিল্ডে না থাকা JS চাইলে 404 (rawJsGuard) — সোর্সে ফেরত যাওয়া নেই।
// SERVE_BUILT_JS=true/false শুধু প্রোডাকশনের বাইরে কাজ করে।
// ---------------------------------------------------------------------------
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const BUILT_PUBLIC_DIR = path.join(ROOT, 'build', 'public');
const BUILT_SW = path.join(ROOT, 'build', 'assets', 'service-worker.js');

const serveBuiltJs = (env = process.env) => env.NODE_ENV === 'production' || env.SERVE_BUILT_JS === 'true';

/** public/-এর যে JS ফাইলগুলো বিল্ড হওয়ার কথা (public/ থেকে আপেক্ষিক পথ) */
function clientSources(publicDir = path.join(ROOT, 'public')) {
  const out = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) walk(p); else if (/\.m?js$/i.test(e.name)) out.push(path.relative(publicDir, p));
    }
  };
  walk(publicDir);
  return out;
}

/** বিল্ডে যা নেই তার তালিকা */
function missingBuilds({ builtDir = BUILT_PUBLIC_DIR, builtSw = BUILT_SW, sources = clientSources() } = {}) {
  const missing = sources.filter((f) => !fs.existsSync(path.join(builtDir, f)));
  if (!fs.existsSync(builtSw)) missing.push('service-worker.js');
  return missing;
}

function assertClientBuild(env = process.env, opts) {
  if (!serveBuiltJs(env)) return;
  const missing = missingBuilds(opts);
  if (missing.length) {
    throw new Error(`ব্রাউজারের JS বিল্ড অসম্পূর্ণ (${missing.length}টা ফাইল নেই: ${missing.slice(0, 5).join(', ')}) — আগে "npm run build" চালান।`);
  }
}

/** বিল্ড করা static-এর পরে, public/ static-এর আগে: JS বা সোর্স-ম্যাপ এখানে পৌঁছালে 404 */
function rawJsGuard(req, res, next) {
  let p;
  try { p = decodeURIComponent(req.path); } catch (_) { return res.status(400).end(); }
  if (/\.(m?js|map)$/i.test(path.posix.normalize(p).replace(/[\s.\0]+$/, '')) && !SERVED_ELSEWHERE.has(p)) return res.status(404).end();
  next();
}
const SERVED_ELSEWHERE = new Set(['/service-worker.js']); // নিজের রুট আছে, সেখানেও শুধু বিল্ড করা কপি

module.exports = { serveBuiltJs, clientSources, missingBuilds, assertClientBuild, rawJsGuard, BUILT_PUBLIC_DIR, BUILT_SW };
