// scripts/buildRust.js — native/ → native/livo_core.wasm (Rust লাগে: https://rustup.rs)
// সাথে সোর্সের হ্যাশ লেখে, যাতে সোর্স বদলে wasm না বানালে tests/parity/rustCore.test.js ধরে ফেলে।
const { execFileSync } = require('child_process');
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');

const NATIVE = path.join(__dirname, '..', 'native');

function sourceHash() {
  const files = ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml'];
  for (const dir of ['src', 'data']) files.push(...fs.readdirSync(path.join(NATIVE, dir)).map((f) => `${dir}/${f}`));
  const h = crypto.createHash('sha256');
  for (const f of files.sort()) h.update(`${f}\0`).update(fs.readFileSync(path.join(NATIVE, f), 'utf8').replace(/\r\n/g, '\n')).update('\0');
  return h.digest('hex');
}

if (require.main === module) {
  execFileSync('cargo', ['build', '--release', '--locked', '--target', 'wasm32-unknown-unknown'], { cwd: NATIVE, stdio: 'inherit' });
  fs.copyFileSync(path.join(NATIVE, 'target/wasm32-unknown-unknown/release/livo_core.wasm'), path.join(NATIVE, 'livo_core.wasm'));
  fs.writeFileSync(path.join(NATIVE, 'livo_core.source.sha256'), `${sourceHash()}\n`);
}

module.exports = { sourceHash };
