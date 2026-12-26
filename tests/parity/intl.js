// server-rs/js/intl.js (Rust-এর পাতায় সংখ্যা ও তারিখ লেখা) আর Node-এর Intl একই লেখা দেয় কি না। TZ=UTC-তে চলে।
process.env.TZ = 'UTC';
const fs = require('fs'); const path = require('path');
const KINDS = ['toLocaleString', 'toLocaleDateString', 'toLocaleTimeString'];
const real = { n: Number.prototype.toLocaleString, d: Object.fromEntries(KINDS.map((k) => [k, Date.prototype[k]])) };
(0, eval)(fs.readFileSync(path.join(__dirname, '../../server-rs/js/intl.js'), 'utf8')); // eslint-disable-line no-eval
const mine = { n: Number.prototype.toLocaleString, d: Object.fromEntries(KINDS.map((k) => [k, Date.prototype[k]])) };
Number.prototype.toLocaleString = real.n; Object.assign(Date.prototype, real.d);

let checks = 0; const bad = [];
const eq = (label, a, b) => { checks++; if (a !== b) bad.push(`${label}: ${JSON.stringify(a)} ≠ ${JSON.stringify(b)}`); };
const nums = [0, -0, 1, 9.995, 1.005, 0.0005, 0.00049, 999.9995, 99999, 100000, 1234567.891, -1234.5, 1e21, 1.5e-7, NaN, Infinity];
let seed = 7; const rnd = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
for (let i = 0; i < 3000; i++) nums.push(Number(((rnd() - 0.3) * 10 ** Math.floor(rnd() * 12)).toFixed(Math.floor(rnd() * 6))));
for (const n of nums) for (const l of [undefined, 'en-US', 'en-GB', 'en-IN', 'bn-BD']) for (const o of [undefined, { minimumFractionDigits: 2, maximumFractionDigits: 2 }, { minimumFractionDigits: 2 }, { maximumFractionDigits: 0 }, { maximumFractionDigits: 2 }]) eq(`${n} ${l} ${JSON.stringify(o)}`, mine.n.call(n, l, o), real.n.call(n, l, o));

const DHAKA = { timeZone: 'Asia/Dhaka' }; const HM = { hour: 'numeric', minute: '2-digit' }; const MD = { month: 'short', day: 'numeric' };
const forms = [
  [['en-US', 'en-GB', 'bn-BD', undefined], KINDS, [undefined, DHAKA]], [['en-CA'], ['toLocaleDateString'], [undefined, DHAKA]],
  [['en-US', 'bn-BD', 'en-GB'], ['toLocaleString', 'toLocaleDateString'], [MD, { ...MD, year: 'numeric' }, { ...MD, ...HM }, { ...MD, hour: '2-digit', minute: '2-digit' }, { ...MD, year: 'numeric', ...HM }, { ...MD, year: 'numeric', ...HM, second: '2-digit' }]],
  [['en-US', 'bn-BD', 'en-GB'], ['toLocaleTimeString', 'toLocaleString'], [HM, { ...HM, second: '2-digit', ...DHAKA }]],
  [['en-US'], ['toLocaleString'], [{ ...DHAKA, hour: 'numeric', hour12: false }]],
  [['en-GB'], ['toLocaleString'], [{ ...DHAKA, dateStyle: 'medium', timeStyle: 'short' }, { ...DHAKA, day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit' }, { ...DHAKA, day: '2-digit', month: 'short', hour: '2-digit', minute: '2-digit', second: '2-digit' }]],
  [['en-GB', 'bn-BD'], ['toLocaleDateString'], [{ ...DHAKA, weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }]]
];
const dates = [new Date(NaN)]; for (let i = 0; i < 400; i++) dates.push(new Date(Date.UTC(2020 + Math.floor(rnd() * 9), i % 12, 1 + Math.floor(rnd() * 28), i % 24, Math.floor(rnd() * 60), Math.floor(rnd() * 60))));
for (const d of dates) for (const [ls, ks, os] of forms) for (const l of ls) for (const k of ks) for (const o of os) eq(`${k} ${+d} ${l} ${JSON.stringify(o)}`, mine.d[k].call(d, l, o), real.d[k].call(d, l, o));
console.log(`সংখ্যা ও তারিখ লেখা: ${checks}টা যাচাই, অমিল ${bad.length}`); bad.slice(0, 20).forEach((b) => console.error(`✗ ${b}`));
process.exit(bad.length ? 1 : 0);
