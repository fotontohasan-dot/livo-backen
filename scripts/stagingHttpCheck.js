#!/usr/bin/env node
// scripts/stagingHttpCheck.js
// শুধু staging: দ্ব্যর্থক HTTP অনুরোধ Render (ও থাকলে Cloudflare) পেরিয়ে কী উত্তর পায় তা দেখে। Shell থেকে: npm run check:http
// ঠিকানা আসে PUBLIC_APP_URL থেকে। APP_ENV=staging না হলে কোনো অনুরোধ যায় না।
const net = require('node:net');
const tls = require('node:tls');
const isStaging = (env) => [env.APP_ENV, env.NODE_ENV].some((v) => String(v || '').trim().toLowerCase() === 'staging');

const HIDDEN = 'GET /__hidden_request HTTP/1.1\r\nX-Ignore: x';
const chunkedZero = `0\r\n\r\n${HIDDEN}`;
const CASES = [
  ['Content-Length ও Transfer-Encoding একসাথে', `Content-Length: ${chunkedZero.length}\r\nTransfer-Encoding: chunked\r\n\r\n${chunkedZero}`],
  ['দুটো আলাদা Content-Length', 'Content-Length: 1\r\nContent-Length: 6\r\n\r\nabcdef'],
  ['অচেনা Transfer-Encoding', 'Transfer-Encoding: xchunked\r\n\r\n0\r\n\r\n'],
  ['হেডারের নামে ফাঁকা', 'Transfer-Encoding : chunked\r\n\r\n0\r\n\r\n']
];

function send(url, text, waitMs) {
  return new Promise((resolve) => {
    const secure = url.protocol === 'https:';
    const port = Number(url.port) || (secure ? 443 : 80);
    const s = secure ? tls.connect({ host: url.hostname, port, servername: url.hostname, ALPNProtocols: ['http/1.1'] }) : net.connect(port, url.hostname);
    let out = '';
    const done = () => { s.destroy(); resolve(out); };
    s.setTimeout(waitMs, done);
    s.on(secure ? 'secureConnect' : 'connect', () => s.write(text));
    s.on('data', (d) => { out += d; });
    s.on('close', done);
    s.on('error', done);
  });
}

const statuses = (text) => [...text.matchAll(/HTTP\/1\.1 (\d{3})/g)].map((m) => Number(m[1]));

async function run({ env = process.env, log = console, waitMs = 5000 } = {}) {
  if (!isStaging(env)) { log.error('থেমে গেছে: APP_ENV=staging নয়। এই পরীক্ষা শুধু staging-এ চলে।'); return 2; }
  let url;
  try { url = new URL(env.PUBLIC_APP_URL); } catch { log.error('PUBLIC_APP_URL ঠিক নেই'); return 2; }
  const healthy = async () => {
    const all = await Promise.all(Array.from({ length: 5 }, () => send(url, `GET /health HTTP/1.1\r\nHost: ${url.host}\r\nConnection: close\r\n\r\n`, waitMs)));
    return all.every((r) => statuses(r).join() === '200');
  };
  if (!await healthy()) { log.error('❌ /health থেকে 200 আসেনি, পরীক্ষা শুরু হয়নি'); return 1; }
  let bad = 0;
  for (const [name, tail] of CASES) {
    const got = statuses(await send(url, `POST /login HTTP/1.1\r\nHost: ${url.host}\r\nContent-Type: application/x-www-form-urlencoded\r\n${tail}`, waitMs));
    // একটাই 4xx উত্তর, অথবা উত্তর ছাড়াই সংযোগ বন্ধ; আর পরের সাধারণ অনুরোধগুলো ঠিক থাকতে হবে
    const ok = got.length <= 1 && got.every((c) => c >= 400 && c < 500) && await healthy();
    if (!ok) bad += 1;
    log.log(`${ok ? '✅' : '❌'} ${name}: ${got.join(', ') || 'সংযোগ বন্ধ'}`);
  }
  log.log(bad ? `❌ ${bad}টা ঠিক নয়` : '✅ সব ঠিক');
  return bad ? 1 : 0;
}

if (require.main === module) {
  require('dotenv').config({ quiet: true });
  run().then((code) => process.exit(code));
}

module.exports = { run, CASES };
