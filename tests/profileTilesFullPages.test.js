// মালিকের সিদ্ধান্ত (ডিসেম্বর ২০২৬): বাজির ইতিহাস, লাভ-লস ও লেনদেন ইতিহাস পপআপে নয় — পুরো পেজে খোলে।
const fs = require('fs');
const path = require('path');
const idx = fs.readFileSync(path.join(__dirname, '..', 'views/profile/index.ejs'), 'utf8');

test.each(['/profile/history', '/profile/stats', '/profile/transactions'])('%s লিংকে পপআপ (data-pm) নেই', (href) => {
  const tags = [...idx.matchAll(new RegExp(`<a[^>]*href="${href}"[^>]*>`, 'g'))].map((m) => m[0]);
  expect(tags.length).toBeGreaterThan(0);
  tags.forEach((tag) => expect(tag).not.toContain('data-pm='));
});
