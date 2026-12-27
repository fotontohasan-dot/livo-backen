// services/rustBus.js
// সামনের Rust সার্ভার যখন সকেট ধরে রাখে (LIVO_SOCKET=1, server-rs/src/hub.rs): এখানকার খবরগুলো একটা খোলা লাইনে তার কাছে যায়।
// লাইন না থাকলে শেষ কয়েকশো খবর জমে, জুড়লে যায়।
const KEEP = 500;
let out = null; const kept = [];
function push(what) {
  const line = `${JSON.stringify(what)}\n`;
  if (out) { out.write(line); return; }
  if (kept.length >= KEEP) kept.shift();
  kept.push(line);
}
const to = (rooms) => ({
  to: (room) => to([...rooms, room]), in: (room) => to([...rooms, room]),
  emit: (event, payload) => push({ rooms, event, payload: payload === undefined ? null : payload }), disconnectSockets: () => push({ rooms, kick: true })
});
/** সার্ভার বন্ধের আগে খোলা লাইনটা ছাড়া */
let closing = false;
const close = () => { closing = true; if (out) out.end(); };
const enabled = () => process.env.LIVO_SOCKET === '1';
/** Rust-এর খোলা অনুরোধ; সংযোগ ছিঁড়লে সে আবার আসে */
function attach(res) {
  if (closing) { res.writeHead(503, { Connection: 'close' }); res.end(); return; } // নইলে আবার জোড়া লাইনে সার্ভার বন্ধ হতে পারত না
  res.writeHead(200, { 'Content-Type': 'application/x-ndjson', 'Cache-Control': 'no-store' }); res.write('\n');
  out = res; kept.splice(0).forEach((l) => res.write(l));
  const beat = setInterval(() => res.write('\n'), 15000); if (beat.unref) beat.unref();
  res.on('close', () => { clearInterval(beat); if (out === res) out = null; });
}
module.exports = { enabled, attach, close, bus: to([]), forget: (user) => push({ forget: Number(user) }) };
