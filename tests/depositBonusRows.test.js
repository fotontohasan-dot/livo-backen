// স্বাগতম, দৈনিক ও সাপ্তাহিক বোনাস: প্রমোশন পাতা থেকে "আমার পুরস্কার"-এ; দেখানো হার কোডের আসল হারের সাথে মেলে।
const fs = require('fs');
const path = require('path');
const read = (p) => fs.readFileSync(path.join(__dirname, '..', p), 'utf8');

describe('ডিপোজিট বোনাসের সারি', () => {
  test('শুধু পুরস্কার পাতায় আছে, প্রমোশন পাতায় নেই', () => {
    expect(read('views/profile/rewards.ejs')).toContain('data-rm2="dep-<%= x[0] %>"');
    expect(read('views/promotions.ejs')).not.toMatch(/promo_[123]_|data-pc-open|promo-page/);
  });

  test('পপ-আপের হার ও সর্বোচ্চ সীমা routes/payment.js-এর সাথে এক', () => {
    const pay = read('routes/payment.js');
    const js = read('public/js/reward-flows2.js');
    const first = /depositCountBefore === 0\) return (\d+)/.exec(pay)[1];
    const friday = /if \(isFriday\) return (\d+)/.exec(pay)[1];
    const other = /if \(isFriday\)[^\n]*\n\s*return (\d+)/.exec(pay)[1];
    const max = /MAX_BONUS = (\d+)/.exec(pay)[1];
    expect(js).toContain(`var DEP = { welcome: ${first}, daily: ${other}, friday: ${friday} };`);
    expect(js).toContain(`num(${max})`);
    const en = JSON.parse(read('locales/en.json'));
    expect([en.promo_1_desc_long, en.promo_2_desc_long, en.promo_3_desc_long].map((s) => parseInt(s, 10))).toEqual([+first, +other, +friday]);
  });

  test('তিনটা পপ-আপের ছবি ও আইকন আছে', () => {
    ['welcome', 'daily', 'friday'].forEach((k) => ['', '-s'].forEach((x) =>
      expect(fs.existsSync(path.join(__dirname, '..', `public/img/rewards/dep-${k}${x}.webp`))).toBe(true)));
  });
});
