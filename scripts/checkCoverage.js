// scripts/checkCoverage.js <ফোল্ডার> — CI-র শার্ডগুলোর coverage-final.json জোড়া দিয়ে jest.config.js-এর সব সীমা যাচাই।
const fs = require('fs');
const path = require('path');
const { createCoverageMap } = require('istanbul-lib-coverage');

const root = process.argv[2] || 'shards';
const files = fs.readdirSync(root, { recursive: true }).filter((f) => path.basename(f) === 'coverage-final.json');
if (files.length !== 4) { console.error(`৪টা coverage ফাইল দরকার, পাওয়া গেছে ${files.length}`); process.exit(1); }
const map = createCoverageMap({});
for (const f of files) map.merge(JSON.parse(fs.readFileSync(path.join(root, f), 'utf8')));
const { global: overall, ...perFile } = require('../jest.config.js').coverageThreshold;
const repo = path.join(__dirname, '..');
let bad = false;
function check(name, summary, limits) {
  for (const [k, min] of Object.entries(limits)) {
    const pct = summary ? summary[k].pct : 0;
    if (!(pct >= min)) bad = true;
    console.log(`${pct >= min ? 'OK ' : 'কম'} ${name} ${k}: ${pct}% (সীমা ${min}%)`);
  }
}
check('global', map.getCoverageSummary().toJSON(), overall);
for (const [f, limits] of Object.entries(perFile)) {
  const key = map.files().find((x) => x === path.join(repo, f));
  check(f, key ? map.fileCoverageFor(key).toSummary().toJSON() : null, limits);
}
process.exit(bad ? 1 : 0);
