// K8 — ডক হালনাগাদ: ৩৫x আর নেই, COMMISSION_OFF_NOTES-এর SQL-সতর্কতা আছে, ও লেখা locale লাইন-নম্বর আসলেই মেলে।
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');

describe('docs/REFERRAL_CURRENT_STATE.md', () => {
  const lines = read('docs', 'REFERRAL_CURRENT_STATE.md').split('\n');
  test('ডিপোজিট-বোনাস (লাইন ২২) ও ফ্রি বেট (লাইন ৩০)-এ ৩৫x নেই, ৫x আছে', () => {
    expect(lines[21]).not.toContain('৩৫x');
    expect(lines[21]).toContain('ক্যাসিনো ৫x');
    expect(lines[29]).not.toContain('৩৫x');
    expect(lines[29]).toContain('(৫x)');
  });
});

describe('docs/COMMISSION_OFF_NOTES.md', () => {
  const md = read('docs', 'COMMISSION_OFF_NOTES.md');
  test('শীর্ষে (প্রথম ৫ লাইনে) "SQL কখনো চালানো নয়" সতর্কতা', () => {
    expect(md.split('\n').slice(0, 5).join('\n')).toContain('SQL কখনো চালানো নয়');
  });
  test('লেখা locale লাইন-নম্বর আসলেই ওই কী-র লাইন (bn ও en)', () => {
    const refs = [['referral_terms', 642], ['ref_tagline', 2422], ['ref_commission', 2425],
      ['adms_referral_commission', 2527], ['adms_tier1', 2528],
      ['adms_ref_tier2_percent', 3532], ['adms_ref_tier3_percent', 3533]];
    for (const lang of ['bn', 'en']) {
      const L = read('locales', `${lang}.json`).split('\n');
      for (const [key, n] of refs) expect(L[n - 1]).toContain(`"${key}"`);
    }
    for (const [key, n] of refs) expect(md).toContain(String(n));
  });
  test('পুরনো ভুল লাইন-নম্বর (:648/:2438/:2543/:2544/settings.ejs:62-63) আর নেই', () => {
    for (const stale of ['bn.json:648', 'bn.json:2438', '(`:2543`)', '(`:2544`)', 'settings.ejs:62-63']) {
      expect(md).not.toContain(stale);
    }
  });
});
