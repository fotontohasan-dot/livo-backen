// docs/API_SECURITY_AUDIT.md বানায়। তথ্য হাতে লেখা নয়: রুট-তালিকা অ্যাপ থেকে, অনুমতি tests/fixtures/routeAccess.json
// থেকে, বাকিটা হ্যান্ডলারের কোড থেকে। নতুন করে লিখতে: npm run audit:routes
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '../..');
const DOC = path.join(ROOT, 'docs/API_SECURITY_AUDIT.md');
const ACCESS = require('../fixtures/routeAccess.json');

const GROUPS = [
  ['Admin', /^\/admin|^\/payment\/(approve|reject|admin|bulk)/], ['Agent', /^\/(ag|agent)(\/|$)/],
  ['Payment callback', /callback|webhook|\/payment\/(success|fail|cancel|ipn)|^\/wallet/],
  ['KYC', /kyc/i], ['Withdrawal', /withdraw/i], ['Deposit ও Payment', /^\/payment|deposit/i],
  ['Prediction', /prediction|^\/(matches|accumulator|my-bets|sports)/i], ['Referral', /refer/i],
  ['Game', /^\/(games?|live-casino|casino|db-gaming|api\/(live|casino|games|dbg))/i],
  ['Balance', /coins|balance|wallet/i], ['Profile', /^\/profile/], ['অন্যান্য', /./]
];
const groupOf = (r) => (r.path.includes('/admin') && !r.path.startsWith('/admin') ? 'Admin' : GROUPS.find(([, re]) => re.test(r.path))[0]);
const uniq = (src, re) => [...new Set([...src.matchAll(re)].map((m) => m[1] || m[2]).filter(Boolean))];
const some = (list, max = 8) => (list.length > max ? `${list.slice(0, max).join(', ')} +${list.length - max}` : list.join(', '));

const AUTH = { public: 'খোলা', login: 'লগইন সেশন', agent: 'এজেন্ট সেশন', provider: 'স্বাক্ষর/গোপন কী', metrics: 'metrics টোকেন' };
function describe(r) {
  const [who, step] = (ACCESS[r.key] || '?').split(' ');
  const src = r.source || '';
  const path_ = [...r.path.matchAll(/:(\w+)/g)].map((m) => m[1]);
  const body = [...uniq(src, /req\.body\.(\w+)/g), ...[...src.matchAll(/\{([^{}]+)\}\s*=\s*req\.body/g)].flatMap((m) => m[1].split(',').map((x) => x.split(/[:=]/)[0].trim()))];
  const query = uniq(src, /req\.query\.(\w+)/g);
  const request = [path_.length && `path: ${path_.join(', ')}`, query.length && `query: ${some([...new Set(query)])}`, body.length && `body: ${some([...new Set(body)])}`,
    r.method !== 'GET' && AUTH[who] !== AUTH.provider && 'CSRF'].filter(Boolean).join('; ');
  const isAdmin = !AUTH[who];
  const tables = uniq(src, /\b(?:FROM|JOIN|INTO|UPDATE)\s+([a-z][a-z_]{2,})\b/g).filter((t) => !['set', 'select', 'where', 'skip'].includes(t));
  const calls = uniq(src, /\b(?:await|=)\s+([a-zA-Z]+(?:Svc|Service|Wallet|Manager)?\.[a-zA-Z]+)\(/g).filter((c) => !/^(pool|client|res|req|Object|Promise|Math|JSON|Number|String|Array|Date|crypto|bcrypt|cache|path|fs)\./.test(c));
  const views = uniq(src, /res\.render\(\s*['"]([^'"]+)['"]/g);
  const response = [views.length && `পাতা ${some(views, 3)}`, /\.json\(/.test(src) && 'JSON', /res\.redirect/.test(src) && 'redirect', /sendFile|\.pipe\(|res\.download|Content-Disposition/.test(src) && 'ফাইল'].filter(Boolean).join(', ');
  const own = /session\.user\.id|\buid\(req\)|req\.session\.user\b/.test(src);
  const privacy = isAdmin ? 'কর্মীর অনুমতি অনুযায়ী' : who === 'agent' ? 'শুধু নিজের ইউজার' : own ? 'শুধু নিজের (id সেশন থেকে)' : who === 'login' ? 'সার্ভিসের মাধ্যমে নিজের বা সাধারণ তথ্য' : who === 'provider' ? 'প্রোভাইডারের দরকারি ঘর' : 'প্রকাশ্য তথ্য';
  const logging = [/logEvent/.test(src) && 'audit_logs', /logAdminAction|admin_logs/.test(src) && 'admin_logs', /console\.error/.test(src) && 'ত্রুটির লগ'].filter(Boolean).join(', ');
  return [`\`${r.key}\``, request || 'কিছু না', isAdmin ? 'অ্যাডমিন সেশন + 2FA' : AUTH[who],
    isAdmin ? `${who}${step ? ` ${step}` : ''}` : who === 'public' ? 'লাগে না' : who === 'login' ? 'চালু অ্যাকাউন্ট' : who,
    [some(tables), calls.length && `সার্ভিস: ${some(calls, 4)}`].filter(Boolean).join('; ') || 'সরাসরি নয়', response || 'সার্ভিস থেকে', privacy, logging || 'HTTP লগ'];
}

// ---- Socket ----
const SOCKET_NOTES = require('../fixtures/socketEvents.json');
/** কোডে থাকা সব Socket event: in = ক্লায়েন্ট থেকে, out = সার্ভার থেকে */
function socketEvents() {
  const found = new Set();
  for (const f of fs.readdirSync(path.join(ROOT, 'services')).filter((x) => x.endsWith('.js'))) {
    const src = fs.readFileSync(path.join(ROOT, 'services', f), 'utf8');
    if (!/emitBus|socket\.on\(/.test(src)) continue;
    for (const m of src.matchAll(/socket\.on\(\s*['"]([\w:]+)['"]/g)) found.add(`in ${m[1]}`);
    for (const m of src.matchAll(/(?:\b(?:b|bus|io|room)|\))\.emit\(\s*['"]([\w:-]+)['"]/g)) found.add(`out ${m[1]}`);
  }
  return [...found].sort();
}

const HEAD = ['রুট', 'Request', 'Authentication', 'Authorization', 'Database', 'Response', 'Privacy', 'Logging'];
const row = (cells) => `| ${cells.map((c) => String(c).replace(/\|/g, ' বা ').replace(/\s+/g, ' ')).join(' | ')} |`;
const table = (head, rows) => [row(head), row(head.map(() => '---')), ...rows.map(row)].join('\n');

function render(routes) {
  const by = new Map(GROUPS.map(([g]) => [g, []]));
  for (const r of routes) by.get(groupOf(r)).push(r);
  const parts = [`# API ও Socket তালিকা

এই ফাইল কোড থেকে নিজে তৈরি হয় (\`npm run audit:routes\`), হাতে বদলাবেন না। মোট রুট: ${routes.length}, Socket event: ${socketEvents().length}।

- **Authentication / Authorization**: \`tests/fixtures/routeAccess.json\` থেকে। \`tests/security/routeAccessMatrix.test.js\` আসল অনুরোধ পাঠিয়ে প্রতিটা ঘর মেলায়।
- **Request, Database, Response, Logging**: হ্যান্ডলারের কোডে সরাসরি যা আছে। সার্ভিসের ভেতরের টেবিল আলাদা করে লেখা নেই, সার্ভিসের নাম আছে।
- **Privacy**: কার তথ্য ফেরত যায়। দুই ইউজারের পরীক্ষা: \`twoUserOwnership\`, \`routeOwnershipSweep\`, \`userJsonLeakSweep\`।
- "HTTP লগ" মানে আলাদা audit সারি নেই, শুধু সাধারণ অনুরোধের লগ।
- \`+2fa\` = প্রতিবার নতুন কোড, \`+recent2fa\` = সম্প্রতি কোড দেওয়া থাকতে হবে।

নতুন রুট বা Socket event এখানে না থাকলে \`tests/security/apiAudit.test.js\` ব্যর্থ হয়।
`];
  for (const [g, list] of by) if (list.length) parts.push(`## ${g} (${list.length})\n\n${table(HEAD, list.sort((a, b) => a.path.localeCompare(b.path) || a.method.localeCompare(b.method)).map(describe))}\n`);
  parts.push(`## Socket\n\n${table(['Event', ...HEAD.slice(1)], socketEvents().map((e) => [`\`${e}\``, ...(SOCKET_NOTES[e] || ['?'])]))}\n`);
  return parts.join('\n');
}
/** ডকুমেন্টে লেখা রুট ও event */
const documented = () => new Set([...fs.readFileSync(DOC, 'utf8').matchAll(/^\| `([^`]+)` \|/gm)].map((m) => m[1]));

module.exports = { render, socketEvents, documented, describe, DOC, SOCKET_NOTES };
