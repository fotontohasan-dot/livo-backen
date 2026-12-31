// scripts/vendorScripts.js
// ---------------------------------------------------------------------------
// তৃতীয় পক্ষের ব্রাউজার লাইব্রেরি নিজের অরিজিন থেকে — /js/vendor/<file>।
//
// আগে chart.js / canvas-confetti / three.js আসত cdn.jsdelivr.net ও
// cdnjs.cloudflare.com থেকে, আর CSP-র script-src ওই দুই ডোমেইনকে পুরোপুরি অনুমতি
// দিত। এখন এগুলো npm প্যাকেজ (package-lock-এ integrity
// হ্যাশসহ নির্দিষ্ট ভার্সন) থেকে সার্ভ হয় এবং script-src থেকে CDN সরানো হয়েছে।
// সোর্স-ম্যাপ রেফারেন্স সরানো হয় (.map রিকোয়েস্ট ফায়ারওয়ালে প্রোব হিসেবে গোনা হয়)।
// ---------------------------------------------------------------------------

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');

// URL-এর ফাইলনাম → node_modules-এর ভেতরের পাথ
const VENDOR_SCRIPTS = Object.freeze({
  'chart.umd.min.js': ['chart.js', 'dist', 'chart.umd.min.js'],
  'confetti.browser.js': ['canvas-confetti', 'dist', 'confetti.browser.js'],
  // three.js এখন শুধু ES module হিসেবে আসে: module ফাইলটা নিজে core ফাইলটা আনে
  'three.module.js': ['three', 'build', 'three.module.js'],
  'three.core.js': ['three', 'build', 'three.core.js']
});
// scripts/buildClientJs.js এগুলোর ছোট করা কপি এখানে রাখে
const MINIFIED_DIR = path.join(ROOT, 'build', 'vendor');
const MODULES = Object.freeze(['three.module.js', 'three.core.js']);

function vendorFilePath(name) {
  if (!Object.prototype.hasOwnProperty.call(VENDOR_SCRIPTS, name)) return null;
  return path.join(ROOT, 'node_modules', ...VENDOR_SCRIPTS[name]);
}

module.exports = { VENDOR_SCRIPTS, MODULES, MINIFIED_DIR, vendorFilePath };
