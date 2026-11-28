// ধাপ ২: লাকি হুইল UI — ঘরে অঙ্ক দেখানো, "?" নয়, পপআপ
const fs = require('fs');
const path = require('path');

const js = fs.readFileSync(path.join(__dirname, '..', 'public/js/views/profile-wheel.js'), 'utf8');
const ejs = fs.readFileSync(path.join(__dirname, '..', 'views/profile/wheel.ejs'), 'utf8');

describe('wheel UI', () => {
  test('ঘরে "?" আঁকা হয় না', () => {
    expect(js).not.toMatch(/fillText\(\s*'\?'/);
  });
  test('ঘরের অঙ্ক ৳ চিহ্নসহ আঁকা হয় ও শূন্য ঘরে "আবার চেষ্টা করুন"', () => {
    expect(js).toContain('\\u09F3');
    expect(js).toContain('bold 20px');
    expect(js).toContain('\\u0986\\u09AC\\u09BE\\u09B0');
  });
  test('ভিউ সার্ভার থেকে segments কনফিগে পাঠায়', () => {
    expect(ejs).toMatch(/segments:\s*Array\.isArray\(locals\.segments\)/);
  });
  test('পপআপ: জিতলে "আপনি ৳X জিতেছেন", নইলে "আবার চেষ্টা করুন"', () => {
    expect(js).toContain('জিতেছেন');
    expect(js).toContain("'আবার চেষ্টা করুন'");
    expect(ejs).toContain('id="winModal"');
  });
  test('পপআপ সার্ভার ফলাফল (data.prize) থেকে', () => {
    expect(js).toMatch(/showWinPopup\(Number\(data\.prize\)\)/);
  });
});
