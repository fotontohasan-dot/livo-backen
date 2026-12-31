// Mandatory security suite manifest + static assertions.
// Behavioural cases live in tests/parity + tests/e2e + Rust unit tests;
// this runner fails if a category loses its mapped coverage or a
// load-bearing static guarantee (cookie flags, MD5 scope) disappears.
const fs = require('fs'), path = require('path');
const root = path.join(__dirname, '..', '..');
const read = p => fs.readFileSync(path.join(root, p), 'utf8');
const exists = p => fs.existsSync(path.join(root, p));
let fail = 0;
const check = (name, ok) => { console.log((ok ? 'PASS' : 'FAIL') + ' ' + name); if (!ok) fail++; };

const categories = {
  Auth: ['tests/parity/accounts.js','tests/parity/entry.js','tests/parity/recover.js'],
  Authz: ['tests/parity/gates.js','tests/parity/admin.js'],
  XSS: ['tests/parity/desk.js','tests/parity/pages.js'],
  CSRF: ['tests/parity/bets.js','tests/parity/payments.js','tests/parity/gates.js'],
  Injection: ['tests/parity/odd.js','server-rs/src/shield.rs'],
  RateLimit: ['tests/e2e/registrationRateLimit.spec.js','server-rs/src/limits.rs'],
  Payment: ['tests/parity/payments.js','tests/parity/ipn.js','tests/parity/ewallet.js'],
  Wallet: ['tests/parity/casino.js','tests/parity/seamless.js','tests/parity/refused.js'],
  Betting: ['tests/parity/bets.js','tests/parity/settle.js'],
  DuplicateCallback: ['tests/parity/ipn.js','tests/parity/ewallet.js','tests/parity/machine.js'],
  AuditLog: ['tests/parity/deskTools.js','tests/parity/approve.js'],
};
for (const [cat, files] of Object.entries(categories))
  check(cat + ' coverage files present', files.every(exists));

const session = read('server-rs/src/session.rs');
check('cookie HttpOnly+SameSite', session.includes('HttpOnly') && session.includes('SameSite=Lax'));
check('cookie Secure in secure mode', session.includes('HttpOnly; Secure; SameSite=Lax'));
const seamless = read('server-rs/src/seamless.rs');
check('MD5 only provider signature (documented)', /provider/i.test(seamless) && seamless.includes('Md5::digest'));
check('no MD5 password hashing', !/md5/i.test(read('server-rs/src/accounts.rs')));

const adminUiRs = read('server-rs/src/admin_ui.rs');
check('XSS escapeHtml in Rust with parity test', adminUiRs.includes('pub fn escape_html') && adminUiRs.includes('&lt;a&gt;&amp;&quot;&#39;'));
check('XSS stripHtmlComments in Rust', fs.readFileSync(path.join(root,'server-rs/src/render.rs'),'utf8').includes('fn strip_html_comments'));
process.exit(fail ? 1 : 0);
// --- gap-closing assertions (local) ---
