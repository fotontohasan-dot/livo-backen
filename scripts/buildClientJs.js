#!/usr/bin/env node
/**
 * scripts/buildClientJs.js
 *
 * ব্রাউজারে যে JS যায় (public/js/**, public/pwa.js) সেগুলো প্রোডাকশনে
 * সোর্স হিসেবে না পাঠিয়ে মিনিফাই + অবফাসকেট করা কপি পাঠানো হয়:
 *
 *   public/js/foo.js  →  build/public/js/foo.js
 *   public/pwa.js     →  build/public/pwa.js
 *
 * কী হয়:
 *   ১. terser — সব কমেন্ট (বাংলা ডেভ-নোটসহ) মুছে ফেলা, লোকাল নাম ছোট করা, কম্প্রেস।
 *   ২. javascript-obfuscator — স্ট্রিং অ্যারেতে লুকানো (base64), আইডেন্টিফায়ার হেক্স নাম।
 *      eval/new Function ব্যবহার করে না, তাই CSP (script-src নন-ইনলাইন) অক্ষত থাকে।
 *   ৩. সোর্স ম্যাপ তৈরি হয় না — কোনো .map ফাইল কখনো পাবলিক হয় না।
 *
 * সুরক্ষা জাল: কোনো ফাইলের অবফাসকেশন ব্যর্থ হলে শুধু মিনিফাই করা কপি,
 * মিনিফাইও ব্যর্থ হলে সেই ফাইলটা বাদ (তখন আসল public/ কপিই সার্ভ হয়) —
 * ডিপ্লয় কখনো এই ধাপের কারণে ভাঙে না। প্রতিটা আউটপুট vm.Script দিয়ে
 * সিনট্যাক্স-যাচাই করা হয়।
 *
 * সত্যি কথা: ব্রাউজারে যা চলে তা ব্রাউজারকে পাঠাতেই হয়, তাই অবফাসকেশন
 * পড়া/বোঝা অনেক কঠিন করে, অসম্ভব নয়। আসল সুরক্ষা হলো সব সংবেদনশীল লজিক
 * (টাকা, ব্যালেন্স, পেমেন্ট, API কী) শুধু সার্ভারে থাকা — এই প্রজেক্টে তা-ই আছে।
 */
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const crypto = require('crypto');
const { minify } = require('terser');
const JavaScriptObfuscator = require('javascript-obfuscator');
const { MODULES, MINIFIED_DIR, vendorFilePath } = require('../utils/vendorScripts');

const ROOT = path.join(__dirname, '..');
const SRC_PUBLIC = path.join(ROOT, 'public');
const OUT_PUBLIC = path.join(ROOT, 'build', 'public');
// সার্ভিস ওয়ার্কার app.js-এর রুট থেকে সার্ভ হয় এবং সেখানে __ASSET_VERSION__ প্লেসহোল্ডার
// বদলানো হয় — তাই এটা শুধু মিনিফাই (অবফাসকেট নয়: স্ট্রিং-অ্যারে প্লেসহোল্ডার লুকিয়ে ফেলত)।
const SW_SRC = path.join(ROOT, 'assets', 'service-worker.js');
const SW_OUT = path.join(ROOT, 'build', 'assets', 'service-worker.js');

const TERSER_OPTIONS = {
  ecma: 2018,
  compress: { passes: 2, drop_debugger: true },
  // টপ-লেভেল নাম রাখা হয় — কিছু স্ক্রিপ্ট একে অপরের গ্লোবাল ফাংশন ব্যবহার করে
  mangle: { toplevel: false },
  format: { comments: false },
  sourceMap: false
};

const OBFUSCATOR_OPTIONS = {
  compact: true,
  target: 'browser',
  sourceMap: false,
  renameGlobals: false,
  identifierNamesGenerator: 'hexadecimal',
  stringArray: true,
  stringArrayEncoding: ['base64'],
  stringArrayThreshold: 1,
  stringArrayRotate: true,
  stringArrayShuffle: true,
  splitStrings: false,
  // নিচেরগুলো বন্ধ — পারফরম্যান্স (বাংলাদেশের কম-দামি মোবাইল) ও স্থিতিশীলতার জন্য
  controlFlowFlattening: false,
  deadCodeInjection: false,
  selfDefending: false,
  debugProtection: false,
  disableConsoleOutput: false,
  transformObjectKeys: false,
  unicodeEscapeSequence: false
};

function listSources() {
  const out = [];
  const walk = (dir) => {
    for (const name of fs.readdirSync(dir)) {
      const p = path.join(dir, name);
      const st = fs.statSync(p);
      if (st.isDirectory()) walk(p);
      else if (name.endsWith('.js') && !name.endsWith('.min.js')) out.push(p);
    }
  };
  walk(path.join(SRC_PUBLIC, 'js'));
  const pwa = path.join(SRC_PUBLIC, 'pwa.js');
  if (fs.existsSync(pwa)) out.push(pwa);
  return out;
}

function compiles(code, filename) {
  try {
    // শুধু পার্স/কম্পাইল — চালানো হয় না
    new vm.Script(code, { filename });
    return true;
  } catch (e) {
    return false;
  }
}

/**
 * একটা সোর্স স্ট্রিং প্রোডাকশন-রূপে বদলায়।
 * @returns {Promise<{code: string|null, mode: 'obfuscated'|'minified'|'skipped'}>}
 */
async function transformSource(source, filename = 'input.js') {
  let minified;
  try {
    const r = await minify(source, TERSER_OPTIONS);
    minified = r.code;
  } catch (e) {
    return { code: null, mode: 'skipped', error: e.message };
  }
  if (!minified || !compiles(minified, filename)) return { code: null, mode: 'skipped' };

  try {
    // প্রতিটা ফাইলের হেল্পার/গ্লোবাল নাম আলাদা প্রিফিক্সে — একই পেজে দুটো
    // অবফাসকেটেড স্ক্রিপ্টের `_0x…` গ্লোবাল নাম যেন কখনো সংঘর্ষ না করে।
    const prefix = '_' + crypto.createHash('sha1').update(filename).digest('hex').slice(0, 6);
    const obf = JavaScriptObfuscator.obfuscate(minified, { ...OBFUSCATOR_OPTIONS, identifiersPrefix: prefix })
      .getObfuscatedCode();
    if (obf && compiles(obf, filename)) return { code: obf, mode: 'obfuscated' };
  } catch (e) { /* নিচে minified-এ fallback */ }
  return { code: minified, mode: 'minified' };
}

async function build({ quiet = false } = {}) {
  fs.rmSync(OUT_PUBLIC, { recursive: true, force: true });
  const files = listSources();
  const stats = { obfuscated: 0, minified: 0, skipped: 0, inBytes: 0, outBytes: 0, skippedFiles: [] };

  for (const src of files) {
    const rel = path.relative(SRC_PUBLIC, src);
    const source = fs.readFileSync(src, 'utf8');
    const { code, mode } = await transformSource(source, rel);
    stats[mode] += 1;
    stats.inBytes += Buffer.byteLength(source);
    if (!code) {
      stats.skippedFiles.push(rel);
      continue;
    }
    const dest = path.join(OUT_PUBLIC, rel);
    fs.mkdirSync(path.dirname(dest), { recursive: true });
    fs.writeFileSync(dest, code);
    stats.outBytes += Buffer.byteLength(code);
  }

  // three.js প্যাকেজে ছোট করা ফাইল থাকে না, তাই এখানে করা হয় (ব্যর্থ হলে আসল ফাইলই যায়)
  fs.rmSync(MINIFIED_DIR, { recursive: true, force: true });
  stats.vendor = 0;
  for (const name of MODULES) {
    try {
      const { code } = await minify(fs.readFileSync(vendorFilePath(name), 'utf8'), { ...TERSER_OPTIONS, ecma: 2020, module: true, compress: { passes: 1 } });
      if (!code) continue;
      fs.mkdirSync(MINIFIED_DIR, { recursive: true });
      fs.writeFileSync(path.join(MINIFIED_DIR, name), code);
      stats.vendor += 1;
    } catch (e) { console.warn(`vendor minify failed (${name}):`, e.message); }
  }

  stats.serviceWorker = 'skipped';
  fs.rmSync(SW_OUT, { force: true });
  if (fs.existsSync(SW_SRC)) {
    try {
      const swSource = fs.readFileSync(SW_SRC, 'utf8');
      const r = await minify(swSource, TERSER_OPTIONS);
      if (r.code && r.code.includes('__ASSET_VERSION__') === swSource.includes('__ASSET_VERSION__') && compiles(r.code, 'service-worker.js')) {
        fs.mkdirSync(path.dirname(SW_OUT), { recursive: true });
        fs.writeFileSync(SW_OUT, r.code);
        stats.serviceWorker = 'minified';
      }
    } catch (e) { /* আসল সোর্সই সার্ভ হবে */ }
  }

  if (!quiet) {
    console.log(
      `🔒 client JS: ${files.length} ফাইল — অবফাসকেটেড ${stats.obfuscated}, শুধু মিনিফাইড ${stats.minified}, বাদ ${stats.skipped}` +
      ` (${(stats.inBytes / 1024).toFixed(0)}KB → ${(stats.outBytes / 1024).toFixed(0)}KB)`
    );
    if (stats.skippedFiles.length) console.warn('⚠️  বাদ পড়া (আসল কপি সার্ভ হবে):', stats.skippedFiles.join(', '));
  }
  return stats;
}

module.exports = { build, transformSource, listSources, OUT_PUBLIC, SRC_PUBLIC, SW_OUT };

if (require.main === module) {
  build().catch((err) => {
    // বিল্ড ভাঙলেও ডিপ্লয় থামে না — আসল public/ কপিই সার্ভ হবে
    console.error('buildClientJs failed (serving unbuilt JS):', err.message);
    process.exit(0);
  });
}
