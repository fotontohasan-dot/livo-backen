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
 * একটা ফাইলও ব্যর্থ, বাদ বা কম হলে, সোর্স-ম্যাপের চিহ্ন বা গোপন মান পেলে বিল্ড exit 1 দেয় —
 * ডিপ্লয় থামে, আগের সংস্করণ চলতে থাকে। সোর্স কখনো বদলি হিসেবে যায় না
 * (server-rs/src/assets.rs)। প্রতিটা আউটপুট vm.Script দিয়ে সিনট্যাক্স-যাচাই করা হয়।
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
const { scanText } = require('./scanSecrets');
const { VENDOR_SCRIPTS, MODULES, MINIFIED_DIR, vendorFilePath } = require('./vendorScripts');

const ROOT = path.join(__dirname, '..');
const SRC_PUBLIC = path.join(ROOT, 'public');
const OUT_PUBLIC = path.join(ROOT, 'build', 'public');
// সার্ভিস ওয়ার্কার আলাদা রুট থেকে (server-rs/src/bits.rs) সার্ভ হয় এবং সেখানে __ASSET_VERSION__ প্লেসহোল্ডার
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

/** public/-এর সব JS */
function listSources(dir = SRC_PUBLIC) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const p = path.join(dir, e.name);
    return e.isDirectory() ? listSources(p) : /\.m?js$/i.test(e.name) ? [p] : [];
  });
}

/** মিনিফাই করা কোডে গোপন কিছু আছে কিনা: পরিচিত ধরনের কী, বা এই মেশিনের env-এর গোপন মান */
function leaks(code, rel, env = process.env) {
  const found = [];
  scanText(code, rel, found);
  const names = Object.keys(env).filter((k) => /(SECRET|TOKEN|PASSWORD|PASSWD|PRIVATE|API_KEY|ENCRYPTION_KEY|DATABASE_URL|REDIS_URL)/.test(k)
    && String(env[k]).length >= 12 && code.includes(env[k]));
  return [...found.map((f) => f.kind), ...names.map((n) => `env ${n}`)];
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
    if (obf && compiles(obf, filename)) return { code: obf, mode: 'obfuscated', minified };
  } catch (e) { /* নিচে minified-এ fallback */ }
  return { code: minified, mode: 'minified', minified };
}

async function build({ quiet = false } = {}) {
  fs.rmSync(OUT_PUBLIC, { recursive: true, force: true });
  fs.rmSync(SW_OUT, { force: true });
  const files = listSources();
  const stats = { files: files.length, obfuscated: 0, inBytes: 0, outBytes: 0, problems: [] };
  const write = (dest, code) => { fs.mkdirSync(path.dirname(dest), { recursive: true }); fs.writeFileSync(dest, code); stats.outBytes += Buffer.byteLength(code); };
  const check = (rel, code, readable) => {
    if (/sourceMappingURL/.test(code)) stats.problems.push(`${rel}: সোর্স-ম্যাপের চিহ্ন`);
    for (const kind of leaks(readable, rel)) stats.problems.push(`${rel}: গোপন মান (${kind})`);
  };

  for (const src of files) {
    const rel = path.relative(SRC_PUBLIC, src);
    const source = fs.readFileSync(src, 'utf8');
    stats.inBytes += Buffer.byteLength(source);
    const { code, mode, minified, error } = await transformSource(source, rel);
    if (mode !== 'obfuscated') { stats.problems.push(`${rel}: ${mode}${error ? ` (${error})` : ''}`); continue; }
    stats.obfuscated += 1;
    check(rel, code, minified);
    write(path.join(OUT_PUBLIC, rel), code);
  }

  // three.js প্যাকেজে ছোট করা ফাইল থাকে না, তাই এখানে করা হয় (ব্যর্থ হলে আসল ফাইলই যায়)
  fs.rmSync(MINIFIED_DIR, { recursive: true, force: true });
  stats.vendor = 0;
  fs.mkdirSync(MINIFIED_DIR, { recursive: true });
  const threeVersion = JSON.parse(fs.readFileSync(path.join(ROOT, 'node_modules', 'three', 'package.json'), 'utf8')).version;
  for (const name of Object.keys(VENDOR_SCRIPTS)) {
    const source = fs.readFileSync(vendorFilePath(name), 'utf8');
    try {
      const small = MODULES.includes(name) ? (await minify(source, { ...TERSER_OPTIONS, ecma: 2020, module: true, compress: { passes: 1 } })).code : source;
      let code = (small || source).replace(/\n\/\/# sourceMappingURL=\S+\s*$/, '\n');
      if (name === 'three.module.js') code = code.replace(/(["'])\.\/three\.core\.js\1/g, `$1./three.core.js?v=${threeVersion}$1`);
      fs.writeFileSync(path.join(MINIFIED_DIR, name), code);
      stats.vendor += 1;
    } catch (e) { console.warn(`vendor minify failed (${name}):`, e.message); }
  }

  // লগইনের ঠিকানা থেকে শহর চেনার তালিকা (server-rs/src/after.rs)
  const geo = path.join(ROOT, 'build', 'geoip');
  fs.mkdirSync(geo, { recursive: true });
  for (const f of ['geoip-city.dat', 'geoip-city6.dat', 'geoip-city-names.dat']) fs.copyFileSync(path.join(ROOT, 'node_modules', 'geoip-lite', 'data', f), path.join(geo, f));

  const swSource = fs.readFileSync(SW_SRC, 'utf8');
  const sw = await minify(swSource, TERSER_OPTIONS).then((r) => r.code, () => null);
  if (sw && sw.includes('__ASSET_VERSION__') === swSource.includes('__ASSET_VERSION__') && compiles(sw, 'service-worker.js')) {
    check('service-worker.js', sw, sw);
    write(SW_OUT, sw);
  } else stats.problems.push('service-worker.js: মিনিফাই হয়নি');

  if (!quiet) console.log(`🔒 client JS: ${stats.obfuscated}/${files.length} ফাইল (${(stats.inBytes / 1024).toFixed(0)}KB → ${(stats.outBytes / 1024).toFixed(0)}KB)`);
  if (stats.problems.length) throw new Error(`ব্রাউজারের JS বিল্ড ব্যর্থ:\n  ${stats.problems.join('\n  ')}`);
  return stats;
}

module.exports = { build, transformSource, listSources, leaks, OUT_PUBLIC, SRC_PUBLIC, SW_OUT };

if (require.main === module) {
  build().catch((err) => { console.error(err.message); process.exit(1); });
}
