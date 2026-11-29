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

  test('অজানা type-এ কাঁচা কী নয়, "বোনাস" ফলব্যাক (JS ও সার্ভার-রেন্ডার দুটোতেই)', () => {
    expect(ejs).toContain('data-l-type-other="<%= t.to_type_other %>"');
    expect(js).toMatch(/L\.types\[p\.type\]\s*\|\|\s*L\.typeOther\s*\|\|\s*p\.type/);
    expect(ejs).toMatch(/t\.to_type_other\s*\|\|\s*ty/);
  });

  test.each(['bn', 'en'])('%s locale-এ সব to_type_* কী ও to_type_other আছে', (lang) => {
    const j = JSON.parse(read('locales', `${lang}.json`));
    for (const ty of [...TYPES, 'other']) {
      expect(typeof j[`to_type_${ty}`]).toBe('string');
      expect(j[`to_type_${ty}`].trim().length).toBeGreaterThan(0);
    }
  });
});
