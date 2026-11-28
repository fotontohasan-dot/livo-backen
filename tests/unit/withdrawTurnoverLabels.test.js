// উত্তোলন পাতার টার্নওভার কার্ড-লেবেলের নতুন কী (বাংলা ও ইংরেজি)। বিদ্যমান কী অপরিবর্তিত।
const fs = require('fs');
const path = require('path');
const load = (l) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../locales', `${l}.json`), 'utf8'));
const NEW_KEYS = ['to_type_free_bet', 'to_type_referral_commission', 'to_type_first_deposit'];

describe.each(['bn', 'en'])('locales/%s.json — to_type_ লেবেল', (lang) => {
  const j = load(lang);
  test.each(NEW_KEYS)('নতুন কী %s আছে, খালি নয়, কী-নামের সমান নয়', (k) => {
    expect(typeof j[k]).toBe('string');
    expect(j[k].trim().length).toBeGreaterThan(0);
    expect(j[k]).not.toBe(k);
  });
  test('বিদ্যমান তিন কী অক্ষত', () => {
    const expected = lang === 'bn'
      ? { to_type_deposit: 'ডিপোজিট বোনাস', to_type_daily: 'দৈনিক রিওয়ার্ড', to_type_referral: 'রেফারেল বোনাস' }
      : { to_type_deposit: 'Deposit bonus', to_type_daily: 'Daily reward', to_type_referral: 'Referral bonus' };
    for (const [k, v] of Object.entries(expected)) expect(j[k]).toBe(v);
  });
});

test('withdraw.ejs-এর লেবেল-নিয়ম (to_type_ + টাইপ, না থাকলে কাঁচা নাম) অপরিবর্তিত', () => {
  const src = fs.readFileSync(path.join(__dirname, '../../views/payment/withdraw.ejs'), 'utf8');
  expect(src).toContain("const k = 'to_type_' + ty;");
  expect(src).toContain('return (t[k] && t[k] !== k) ? t[k] : ty;');
});
