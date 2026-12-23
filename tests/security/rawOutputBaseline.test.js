// নতুন কোনো ${} দিয়ে জোড়া SQL বা <%- (escape ছাড়া HTML) যোগ হলে এই টেস্ট ফেল করে।
// SQL-এ ইউজারের মান সবসময় $1, $2 দিয়ে; views-এ <%= দিয়ে। যেটুকু সত্যিই লাগে (কোডে লেখা কলামের নাম ইত্যাদি),
// যাচাই করে তালিকায় তুলুন: UPDATE_RAW_BASELINE=1 npx jest tests/security/rawOutputBaseline.test.js
const fs = require('fs');
const path = require('path');
const { parse } = require('@babel/parser');

const ROOT = path.join(__dirname, '..', '..');
const BASELINE = path.join(__dirname, '..', 'fixtures', 'rawOutputBaseline.json');
const files = (dir, ext) => fs.readdirSync(path.join(ROOT, dir), { withFileTypes: true })
  .flatMap((e) => (e.isDirectory() ? files(`${dir}/${e.name}`, ext) : e.name.endsWith(ext) ? [`${dir}/${e.name}`] : []));

const SQL_START = /^\s*(SELECT|INSERT\s+INTO|UPDATE|DELETE\s+FROM|WITH|ALTER|CREATE|LOCK|REFRESH|EXPLAIN)\b/;
const SQL_INSIDE = /\b(FROM|WHERE|JOIN|VALUES|ORDER BY|GROUP BY|RETURNING|INTERVAL|LIMIT|OFFSET)\b/;
const isSql = (text) => SQL_START.test(text) || SQL_INSIDE.test(text);

/** SQL লেখার ভেতরের প্রতিটা ${...} ও + জোড়া; '$' + সংখ্যা ($1, $2) বাদ */
function sqlParts(code) {
  const out = [];
  const text = (n) => code.slice(n.start, n.end).replace(/\s+/g, ' ');
  const flat = (n) => (n.type === 'BinaryExpression' && n.operator === '+' ? [...flat(n.left), ...flat(n.right)] : [n]);
  const literal = (n) => (n.type === 'StringLiteral' ? n.value : n.type === 'TemplateLiteral' ? n.quasis.map((q) => q.value.cooked).join(' ') : null);
  const visit = (n) => {
    if (!n || typeof n.type !== 'string') return;
    if (n.type === 'TemplateLiteral' && n.expressions.length && isSql(literal(n))) {
      n.expressions.forEach((e, i) => { if (!n.quasis[i].value.cooked.endsWith('$')) out.push(text(e)); });
    }
    if (n.type === 'BinaryExpression' && n.operator === '+') {
      const parts = flat(n);
      const fixed = parts.map(literal);
      if (isSql(fixed.filter((v) => v !== null).join(' '))) {
        parts.forEach((p, i) => { if (fixed[i] === null && !(i > 0 && String(fixed[i - 1]).endsWith('$'))) out.push(text(p)); });
      }
      parts.forEach(visit);
      return;
    }
    for (const k of Object.keys(n)) {
      if (k === 'loc' || k.endsWith('Comments')) continue;
      [].concat(n[k]).forEach((c) => { if (c && typeof c === 'object') visit(c); });
    }
  };
  visit(parse(code, { sourceType: 'script', allowReturnOutsideFunction: true }).program);
  return out;
}

/** include ও jsonScriptSafe(...) নিজেরাই নিরাপদ, তাই গোনা হয় না */
const htmlParts = (src) => [...src.matchAll(/<%-([\s\S]*?)[-_]?%>/g)].map((m) => m[1].trim().replace(/\s+/g, ' '))
  .filter((e) => !/^(include\s*\(|jsonScriptSafe\()/.test(e));

function scan() {
  const found = {};
  const add = (kind, file, parts) => parts.forEach((e) => { const k = `${kind} ${file} :: ${e}`; found[k] = (found[k] || 0) + 1; });
  const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8');
  const code = ['routes', 'services', 'middleware', 'utils', 'queues'].filter((d) => fs.existsSync(path.join(ROOT, d))).flatMap((d) => files(d, '.js'))
    .concat(['app.js', 'server.js', 'worker.js', 'telegram-bot.js', 'db.js']);
  for (const f of code) add('SQL', f, sqlParts(read(f)));
  for (const f of files('views', '.ejs')) add('HTML', f, htmlParts(read(f)));
  return Object.fromEntries(Object.entries(found).sort(([a], [b]) => (a < b ? -1 : 1)));
}

test('স্ক্যানার ঝুঁকিপূর্ণ লেখা ধরে, নিরাপদটা ছাড়ে', () => {
  expect(sqlParts('db.query(`SELECT * FROM users WHERE name = \'${req.query.name}\'`)')).toEqual(['req.query.name']);
  expect(sqlParts('db.query("SELECT * FROM users WHERE id = " + req.params.id + " LIMIT 1")')).toEqual(['req.params.id']);
  expect(sqlParts('const w = `user_id = $1 ORDER BY ${sort}`')).toEqual(['sort']);
  expect(sqlParts('db.query(`SELECT 1 FROM users WHERE id = $${i}`); log(`hello ${name}`); "a" + b')).toEqual([]);
  expect(htmlParts('<%- user.bio %><%= user.name %><%- include("x", { a }) %><%- jsonScriptSafe({ a }) %>')).toEqual(['user.bio']);
});

test('তালিকার বাইরে নতুন কোনো ${} SQL বা <%- নেই', () => {
  const now = scan();
  if (process.env.UPDATE_RAW_BASELINE === '1' && process.env.CI !== 'true') fs.writeFileSync(BASELINE, `${JSON.stringify(now, null, 1)}\n`);
  const known = JSON.parse(fs.readFileSync(BASELINE, 'utf8'));
  expect(Object.keys(now).length).toBeGreaterThan(50);
  expect(Object.entries(now).filter(([k, n]) => n > (known[k] || 0)).map(([k]) => k)).toEqual([]);
});
