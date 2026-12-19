// গেম-কার্ডের ছবিতে referrerpolicy="no-referrer" থাকা চলবে না।
// কিছু স্টুডিওর ছবির সার্ভার (যেমন Scorpio-র মাধ্যমে আসা EGT Digital) Referer ছাড়া অনুরোধে
// ছবি দেয় না — ব্যাক অফিসে ছবি দেখা যেত, কিন্তু ফ্রন্টএন্ডের কার্ড ফাঁকা থাকত।
// সাইটের সাধারণ নীতি (strict-origin-when-cross-origin) শুধু ডোমেইন পাঠায়, পুরো পাথ নয়।
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const FILES = [
  'views/partials/home-game-card.ejs',
  'views/games/lobby.ejs',
  'public/js/views/games-lobby.js'
];

describe('game card thumbnails send the site Referer', () => {
  test.each(FILES)('%s has no no-referrer on card images', (rel) => {
    const src = fs.readFileSync(path.join(ROOT, rel), 'utf8');
    expect(src).toMatch(/data-fallback=/); // এখনো কার্ডের ছবি এই ফাইলেই আছে
    expect(src).not.toMatch(/referrerpolicy\s*=\s*["']?no-referrer/i);
  });
});
