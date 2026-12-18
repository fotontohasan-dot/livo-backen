// services/gameNameLocale.js
// গেমের নাম দেখানোর সময় প্রোভাইডারের চীনা নাম ইংরেজিতে বদলায় — সাইট বাংলা হোক বা ইংরেজি, গেমের নাম
// সবসময় ইংরেজি (মালিকের নির্দেশ, ১৮ ডিসেম্বর); বাংলা অনুবাদ শুধু সার্চে কাজে লাগে। শুধু ডিসপ্লে — ডাটাবেসের `games.name`
// কখনো বদলায় না, sync/সার্চ/লঞ্চ আগের মতোই প্রোভাইডারের নাম ব্যবহার করে।
// অভিধান: locales/gameNames.json (প্রোভাইডারের চীনা নাম → en/bn)। অভিধানে না থাকলে নাম হুবহু যেমন আছে।

const names = (() => {
  try { return require('../locales/gameNames.json').names || {}; } catch (_) { return {}; }
})();

const HAN = /\p{Script=Han}/u;
const clean = (s) => { let t = String(s || '').trim(); try { t = t.normalize('NFKC'); } catch (_) { /* old runtime */ } return t; };

function localizeName(name, lang) {
  const n = String(name || '');
  if (!n || !HAN.test(n)) return n; // ইংরেজি/অন্য নাম যেমন আছে
  const hit = names[clean(n)];
  if (!hit) return n;
  return hit.en || n; // lang ইচ্ছাকৃতভাবে উপেক্ষিত — গেমের নাম সব ভাষায় ইংরেজি
}

/** গেমের তালিকার কপি, `name` ভাষা অনুযায়ী। আসল অবজেক্ট বদলায় না। */
function localizeGames(list, lang) {
  if (!Array.isArray(list)) return list;
  return list.map((g) => {
    if (!g || !g.name) return g;
    const n = localizeName(g.name, lang);
    return n === g.name ? g : { ...g, name: n };
  });
}

/**
 * সার্চের জন্য: ব্যবহারকারী ইংরেজি/বাংলা নাম লিখলে সেই অনুবাদের প্রোভাইডার-নামগুলো (চীনা) ফেরত দেয়,
 * যাতে `name = ANY(...)` দিয়ে আসল গেমটা মেলে। ডাটাবেসের নাম বদলায় না।
 */
function providerNamesMatching(q) {
  const needle = clean(q).toLowerCase();
  if (needle.length < 2) return [];
  const out = [];
  for (const [zh, v] of Object.entries(names)) {
    if (String(v.en || '').toLowerCase().includes(needle) || String(v.bn || '').toLowerCase().includes(needle)) out.push(zh);
  }
  return out;
}

module.exports = { localizeName, localizeGames, providerNamesMatching };
