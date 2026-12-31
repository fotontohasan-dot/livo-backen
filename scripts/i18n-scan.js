#!/usr/bin/env node
// scripts/i18n-scan.js — ভাষার লেখা যাচাই; কিছু বদলায় না, শুধু রিপোর্ট।
//   ১. bn.json ও en.json-এ একই key আছে কি না, আর কোন লেখা অনুবাদ হয়নি
//   ২. পাতার Rust কোডে t("key") বা te("key") আছে কিন্তু ভাষার ফাইলে key নেই (ইউজার তখন key-এর নামটাই দেখে)
//   ৩. পাতার কোডে সরাসরি বসানো বাংলা, যা ইংরেজিতেও বাংলা থাকে
// ব্যবহার: node scripts/i18n-scan.js [--json]
const fs = require('fs'); const path = require('path');
const ROOT = path.join(__dirname, '..'); const SRC = path.join(ROOT, 'server-rs', 'src'); const BENGALI = /[\u0980-\u09FF]/;
const words = (lang) => JSON.parse(fs.readFileSync(path.join(ROOT, 'locales', `${lang}.json`), 'utf8'));
const bn = words('bn'); const en = words('en'); const files = fs.readdirSync(SRC).filter((f) => /^(partials|views_\w+)\.rs$/.test(f));

const used = new Set(); const hardcoded = [];
for (const f of files) {
  const src = fs.readFileSync(path.join(SRC, f), 'utf8').replace(/#\[cfg\(test\)\]\s*mod tests \{[\s\S]*?\n\}/g, '').replace(/^\s*\/\/.*$/gm, '');
  for (const m of src.matchAll(/\bte?\("([A-Za-z0-9_]+)"\)/g)) used.add(m[1]);
  const shown = src.replace(/<(script|style)[\s\S]*?<\/\1>/gi, ' '); const hits = new Set();
  for (const m of shown.matchAll(/>([^<>"{}]*)</g)) if (BENGALI.test(m[1])) hits.add(m[1].trim().slice(0, 80));
  for (const m of shown.matchAll(/(?:placeholder|title|alt|aria-label)=\\"([^"\\]*)\\"/g)) if (BENGALI.test(m[1])) hits.add(m[1].slice(0, 80));
  if (hits.size) hardcoded.push({ file: f, count: hits.size, samples: [...hits].slice(0, 3) });
}
const result = {
  keys: { bn: Object.keys(bn).length, en: Object.keys(en).length, missingInEn: Object.keys(bn).filter((k) => !(k in en)), missingInBn: Object.keys(en).filter((k) => !(k in bn)), untranslated: Object.keys(bn).filter((k) => bn[k] === en[k] && !BENGALI.test(bn[k]) && bn[k].length > 2) },
  pages: { files: files.length, keysUsed: used.size, missingKeys: [...used].filter((k) => !(k in bn)).sort() }, hardcoded
};
if (process.argv.includes('--json')) console.log(JSON.stringify(result, null, 2));
else {
  console.log(`ভাষার key: bn ${result.keys.bn}, en ${result.keys.en}; en-এ নেই ${result.keys.missingInEn.length}, bn-এ নেই ${result.keys.missingInBn.length}, অনুবাদ হয়নি ${result.keys.untranslated.length}`);
  console.log(`পাতায় ব্যবহৃত ${used.size}; ভাষার ফাইলে নেই ${result.pages.missingKeys.length}: ${result.pages.missingKeys.join(', ')}`);
  console.log(`সরাসরি বসানো বাংলা: ${hardcoded.reduce((a, h) => a + h.count, 0)}`); for (const h of hardcoded) console.log(`  ${h.file}: ${h.count}`);
}
