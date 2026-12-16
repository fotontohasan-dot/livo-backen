'use strict';
// ছবি নেই/লোড হয় না এমন গেমের জন্য ক্যাটাগরি-আর্ট (রিপোর স্থির SVG — রানটাইমে কিছু তৈরি/সেভ হয় না)।
const RULES = [
  ['fishing', /fish|ocean king/i], ['lottery', /lott|keno|bingo/i], ['crash', /crash|aviator|jetx|mines|plinko/i],
  ['poker', /poker|teen ?patti|andar|rummy/i], ['table', /table|card|baccarat|roulette|blackjack|dice|dragon ?tiger|sic ?bo/i],
  ['sports', /sport|football|cricket/i], ['live', /live/i], ['arcade', /arcade/i], ['slots', /slot/i]
];
function fallbackArt(g) {
  const hit = (text) => (RULES.find(([, re]) => re.test(text)) || [])[0];
  // নাম থেকে বিশেষ ধরন আগে, তারপর প্রোভাইডারের ক্যাটাগরি
  const byName = hit(String((g && g.name) || ''));
  const byCat = hit(String((g && g.category) || ''));
  const key = byCat === 'live' ? 'live' : (byName && byName !== 'slots' && byName !== 'live' ? byName : byCat) || 'other';
  return `/images/games/fallback/${key}.svg`;
}
module.exports = { fallbackArt };
