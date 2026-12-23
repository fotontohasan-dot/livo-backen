// GitHub Actions: প্রতিটা action পূর্ণ SHA-তে বাঁধা, অনুমতি ন্যূনতম।
const fs = require('fs');
const path = require('path');

const DIR = path.join(__dirname, '..', '..', '.github', 'workflows');
const files = fs.readdirSync(DIR).filter((f) => /\.ya?ml$/.test(f)).map((f) => [f, fs.readFileSync(path.join(DIR, f), 'utf8')]);

test.each(files)('%s', (name, src) => {
  const uses = src.split('\n').filter((l) => /^\s*(- )?uses:/.test(l));
  expect(uses.length).toBeGreaterThan(0);
  for (const l of uses) expect(l).toMatch(/uses: [\w.-]+\/[\w./-]+@[0-9a-f]{40} # v\d+\.\d+\.\d+$/);
  expect(src).toMatch(/^permissions:\n {2}contents: read$/m);
  const writes = src.split('\n').filter((l) => /^\s+[\w-]+: write\b/.test(l)).map((l) => l.trim().split(' #')[0]);
  expect(writes).toEqual(name === 'codeql.yml' ? ['security-events: write'] : []);
  expect(src).not.toMatch(/pull_request_target/);
});
