// tests/parity/cloud.js
// Turnstile চালু থাকলে (আসল সাইটের মতো) পাতা ও নিরাপত্তা হেডার Node-এর সাথে এক কি না। অন্য টেস্টে এটা বন্ধ থাকে, তাই Cloudflare-এর ঠিকানা
// অনুমোদন না পেয়ে রেজিস্ট্রেশন আটকে যাওয়া একবার আসল সাইটে গিয়ে ধরা পড়েছিল।
const { RUST, NODE, ok, send, finish } = require('./twins');
const PATHS = ['/login', '/login/', '/register', '/', '/games', '/sports', '/matches', '/news', '/promotions', '/leaderboard', '/tournaments', '/privacy', '/terms', '/rules', '/forgot-password', '/nope'];
const CLOUD = 'https://challenges.cloudflare.com';

(async () => {
  for (const p of PATHS) {
    const [a, b] = await Promise.all([RUST, NODE].map((base) => send(base, 'GET', p, { headers: { accept: 'text/html', 'user-agent': 'Mozilla/5.0 (Linux; Android 14) Chrome/126' } })));
    const plain = (r, h) => String(r.headers[h]).replace(/nonce-[^']+/g, 'N').replace(/ws:\/\/[^; ]+/g, 'WS'); ok(a.rust && a.status === b.status, `${p}: ${a.status} ≠ ${b.status}`);
    for (const h of ['content-security-policy', 'content-security-policy-report-only']) ok(plain(a, h) === plain(b, h), `${p} ${h}:\n  Rust ${plain(a, h)}\n  Node ${plain(b, h)}`);
    const csp = plain(a, 'content-security-policy'); const asks = a.body.includes('cf-turnstile'); const open = csp.split(CLOUD).length - 1;
    ok(!asks || open === 2, `${p}: পাতায় যাচাই আছে, কিন্তু ব্রাউজার আটকাবে`); if (p === '/register') ok(asks && a.body.includes(`${CLOUD}/turnstile/v0/api.js`), 'রেজিস্ট্রেশনে যাচাই নেই');
    if (!/^\/(login|register)\/?$/i.test(p)) ok(open === 0, `${p}: Cloudflare-এর ঠিকানা এখানে লাগে না`);
  }
})().then(() => undefined, (e) => e).then(finish('Cloudflare যাচাই'));
