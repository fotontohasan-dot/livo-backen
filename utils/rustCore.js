// utils/rustCore.js
// native/ ফোল্ডারের Rust কোর (WebAssembly) লোড করে ডাকে। সোর্স বদলালে: npm run build:rust
// আলাদা কম্পাইলার বা প্ল্যাটফর্ম-নির্ভর ফাইল লাগে না, তাই Render ও Docker-এর বিল্ড আগের মতোই চলে।
const fs = require('fs');
const path = require('path');

const WASM_FILE = process.env.LIVO_CORE_WASM || path.join(__dirname, '..', 'native', 'livo_core.wasm');
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const wasmModule = new WebAssembly.Module(fs.readFileSync(WASM_FILE));
let core = new WebAssembly.Instance(wasmModule).exports;

// একা পড়ে থাকা surrogate (ভাঙা ইমোজি) UTF-8-এ নেই; U+FFFD বসে, দৈর্ঘ্য একই থাকে
const wellFormed = (_, v) => (typeof v === 'string' ? v.toWellFormed() : v);

function callBytes(name, bytes) {
  try {
    const ptr = core.alloc(bytes.length);
    new Uint8Array(core.memory.buffer, ptr, bytes.length).set(bytes);
    const packed = BigInt.asUintN(64, core[name](ptr, bytes.length));
    core.dealloc(ptr, bytes.length);
    const outPtr = Number(packed >> 32n);
    const outLen = Number(packed & 0xffffffffn);
    const text = decoder.decode(new Uint8Array(core.memory.buffer, outPtr, outLen));
    core.dealloc(outPtr, outLen);
    return JSON.parse(text);
  } catch (err) {
    // Rust মাঝপথে থামলে তার মেমরির অবস্থা অনিশ্চিত; পরের কল যেন নতুন ইনস্ট্যান্স পায়
    core = new WebAssembly.Instance(wasmModule).exports;
    throw new Error(`rust core ${name} failed: ${err.message}`, { cause: err });
  }
}

/** Rust ফাংশন ডাকে; ইনপুট ও ফল JSON হয়ে যায়। */
const call = (name, input = null) => callBytes(name, encoder.encode(JSON.stringify(input, wellFormed)));

/** শুধু সংখ্যা নেয় ও দেয় এমন Rust ফাংশন; আর্গুমেন্ট JS-এর নিয়মেই সংখ্যা হয় (Number(x)), JSON লাগে না। */
function numeric(name) {
  if (typeof core[name] !== 'function') throw new Error(`rust core: ${name} নেই, npm run build:rust চালান`);
  return (...args) => core[name](...args);
}

module.exports = { call, callBytes, numeric };
