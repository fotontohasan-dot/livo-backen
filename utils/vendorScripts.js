// utils/vendorScripts.js
// ---------------------------------------------------------------------------
// তৃতীয় পক্ষের ব্রাউজার লাইব্রেরি নিজের অরিজিন থেকে — /js/vendor/<file>।
//
// আগে chart.js / canvas-confetti / three.js আসত cdn.jsdelivr.net ও
// cdnjs.cloudflare.com থেকে, আর CSP-র script-src ওই দুই ডোমেইনকে পুরোপুরি অনুমতি
// দিত। jsdelivr যেকোনো GitHub/npm ফাইল সার্ভ করে — অর্থাৎ কোথাও HTML ইনজেকশন হলে
// আক্রমণকারী নিজের লেখা স্ক্রিপ্ট `https://cdn.jsdelivr.net/gh/<attacker>/…` থেকে
// চালাতে পারত, CSP আটকাত না। এখন এগুলো npm প্যাকেজ (package-lock-এ integrity
// হ্যাশসহ নির্দিষ্ট ভার্সন) থেকে সার্ভ হয় এবং script-src থেকে CDN সরানো হয়েছে।
// সোর্স-ম্যাপ রেফারেন্স সরানো হয় (.map রিকোয়েস্ট ফায়ারওয়ালে প্রোব হিসেবে গোনা হয়)।
// public/-এর static ফাইলের মতোই app.use দিয়ে মাউন্ট হয়।
// ---------------------------------------------------------------------------

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');

// URL-এর ফাইলনাম → node_modules-এর ভেতরের পাথ
const VENDOR_SCRIPTS = Object.freeze({
  'chart.umd.min.js': ['chart.js', 'dist', 'chart.umd.min.js'],
  'confetti.browser.js': ['canvas-confetti', 'dist', 'confetti.browser.js'],
  'three.min.js': ['three', 'build', 'three.min.js']
});

function vendorFilePath(name) {
  if (!Object.prototype.hasOwnProperty.call(VENDOR_SCRIPTS, name)) return null;
  return path.join(ROOT, 'node_modules', ...VENDOR_SCRIPTS[name]);
}

const cache = new Map();

function readVendor(name) {
  if (cache.has(name)) return cache.get(name);
  const file = vendorFilePath(name);
  if (!file) return null;
  let body;
  try {
    body = fs.readFileSync(file, 'utf8').replace(/\n\/\/# sourceMappingURL=\S+\s*$/, '\n');
  } catch (e) {
    return null;
  }
  cache.set(name, body);
  return body;
}

// app.use('/js/vendor', vendorScriptsMiddleware)
function vendorScriptsMiddleware(req, res, next) {
  if (req.method !== 'GET' && req.method !== 'HEAD') return next();
  const name = String(req.path || '').replace(/^\//, '');
  const body = readVendor(name);
  if (body === null) return next();
  res.type('application/javascript');
  res.set('Cache-Control', 'public, max-age=2592000, immutable');
  return res.send(body);
}

module.exports = { VENDOR_SCRIPTS, vendorFilePath, vendorScriptsMiddleware };
