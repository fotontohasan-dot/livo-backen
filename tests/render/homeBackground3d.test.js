// হোম পেজের পেছনের 3D: সব সময় কার্ডের পেছনে, ক্লিক আটকায় না, আর three.js-এর দুটো ফাইল একই ভার্সনের।
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { version } = require('../../node_modules/three/package.json');
const { VENDOR_SCRIPTS, vendorFilePath, vendorScriptsMiddleware } = require('../../utils/vendorScripts');

const read = (f) => fs.readFileSync(path.join(__dirname, '..', '..', f), 'utf8');
const SCRIPT = read('public/js/views/index-hero3d.js');
const serve = (name) => {
  let body = null;
  vendorScriptsMiddleware({ method: 'GET', path: `/${name}` }, { type() {}, setHeader() {}, set() {}, send(b) { body = b; } }, () => {});
  return body;
};

test('সাজসজ্জা পেছনে থাকে ও ক্লিক আটকায় না', () => {
  const view = read('views/index.ejs');
  const rule = view.match(/\.hero-3d \{[^}]*\}/)[0];
  expect(rule).toMatch(/z-index: -1/);
  expect(rule).toMatch(/pointer-events: none/);
  expect(view).toMatch(/id="hero-3d"[^>]*aria-hidden="true"/);
});

test('three.js module ও core দুটোই আছে, core-এর ঠিকানায় ভার্সন বসে', () => {
  ['three.module.js', 'three.core.js'].forEach((f) => { expect(VENDOR_SCRIPTS[f]).toBeTruthy(); expect(fs.existsSync(vendorFilePath(f))).toBe(true); });
  const body = serve('three.module.js');
  expect(body).toContain(`./three.core.js?v=${version}`);
  expect(body).not.toMatch(/["']\.\/three\.core\.js["']/);
});

/** স্ক্রিপ্টটা নকল ব্রাউজারে চালায়; লোড শুরু হলো কি না ফেরায় */
function starts({ reduced = false, connection = {}, deviceMemory = 4 } = {}) {
  let asked = false;
  const window = { matchMedia: (q) => ({ matches: reduced && /reduced-motion/.test(q) }), requestIdleCallback: () => { asked = true; }, addEventListener() {} };
  vm.runInNewContext(SCRIPT, { window, navigator: { connection, deviceMemory }, document: { readyState: 'complete', getElementById: () => ({ dataset: { three: '/x.js' } }) } });
  return asked;
}

test('মোশন কমানো, ডেটা সেভার, ধীর নেট বা কম মেমরিতে 3D নামানো হয় না', () => {
  expect(starts()).toBe(true);
  expect(starts({ reduced: true })).toBe(false);
  expect(starts({ connection: { saveData: true } })).toBe(false);
  expect(starts({ connection: { effectiveType: '2g' } })).toBe(false);
  expect(starts({ deviceMemory: 1 })).toBe(false);
});
