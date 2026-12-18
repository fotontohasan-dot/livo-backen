const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');

const TYPES = ['deposit', 'daily', 'referral', 'free_bet', 'referral_commission', 'first_deposit'];

describe('উত্তোলন টার্নওভার পপআপ — লাইভ-রিফ্রেশ লেবেল', () => {
  const ejs = read('views', 'payment', 'withdraw.ejs');
  const js = read('public', 'js', 'payment-withdraw.js');

  test.each(TYPES)('টেমপ্লেট %s-এর লেবেল data-l-type-%s হিসেবে পাঠায়', (ty) => {
    expect(ejs).toContain(`data-l-type-${ty}="<%= t.to_type_${ty} %>"`);
  });

  test.each(TYPES)('JS %s-এর লেবেল পড়ে', (ty) => {
    expect(js).toContain(`'data-l-type-${ty}'`);
  });

  // মালিকের সিদ্ধান্ত (১৮ ডিসেম্বর): লাইভ-রিফ্রেশেও সব টার্নওভার একটাই কার্ডে — type-ভিত্তিক শিরোনাম আর নেই,
  // তাই কাঁচা type কী দেখানোর সুযোগই নেই।
  test('লাইভ-রিফ্রেশ JS সব টার্নওভার যোগ করে একটা কার্ড বানায়, type-এর নাম/কাঁচা কী দেখায় না', () => {
    expect(ejs).toContain('data-l-type-other="<%= t.to_type_other %>"');
    expect(js).not.toMatch(/to-row-title/);
    expect(js).not.toMatch(/L\.types\[p\.type\]/);
    expect(js).toMatch(/tot\.remaining \+= Number\(p\.remaining\)/);
  });

  test.each(['bn', 'en'])('%s locale-এ সব to_type_* কী ও to_type_other আছে', (lang) => {
    const j = JSON.parse(read('locales', `${lang}.json`));
    for (const ty of [...TYPES, 'other']) {
      expect(typeof j[`to_type_${ty}`]).toBe('string');
      expect(j[`to_type_${ty}`].trim().length).toBeGreaterThan(0);
    }
  });
});
