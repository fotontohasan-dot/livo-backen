// tests/parity/stopNode.js
// ভেতরের Node-কে কিছুক্ষণ থামিয়ে রেখে কাজ: তখনও উত্তর এলে সেটা Rust-ই দিয়েছে।
const fs = require('fs'); const { NODE } = require('./twins');
const pid = () => fs.readdirSync('/proc').filter((p) => /^\d+$/.test(p)).find((p) => { try { return /node\0(.*\0)?server\.js/.test(fs.readFileSync(`/proc/${p}/cmdline`, 'utf8')) && fs.readFileSync(`/proc/${p}/environ`, 'utf8').split('\0').includes(`PORT=${NODE.port}`); } catch (_) { return false; } });
async function withoutNode(work) {
  const p = Number(pid()); if (!p) throw new Error('ভেতরের Node পাওয়া যায়নি');
  process.kill(p, 'SIGSTOP');
  try { return await Promise.race([work(), new Promise((_, no) => { setTimeout(() => no(new Error('Node ছাড়া উত্তর আসেনি')), 8000).unref(); })]); } finally { process.kill(p, 'SIGCONT'); }
}
module.exports = { withoutNode };
