// scripts/stagingHttpCheck.js: আসল অ্যাপে চালিয়ে দেখা, দুর্বল সার্ভার ধরতে পারে কি না, আর staging ছাড়া চলে কি না।
const net = require('net');
const { server } = require('../helpers/app');
const { run, CASES } = require('../../scripts/stagingHttpCheck');

const quiet = () => { const lines = []; const add = (...a) => lines.push(a.join(' ')); return { lines, log: add, error: add }; };
const envFor = (port) => ({ APP_ENV: 'staging', PUBLIC_APP_URL: `http://127.0.0.1:${port}` });

test('আসল অ্যাপ সব দ্ব্যর্থক অনুরোধ ফেরায়', async () => {
  const log = quiet();
  expect([await run({ env: envFor(server.address().port), log }), log.lines.join('\n')]).toEqual([0, expect.stringContaining('সব ঠিক')]);
  expect(log.lines.filter((l) => l.startsWith('✅'))).toHaveLength(CASES.length + 1);
});

test('যে সার্ভার এসব মেনে নেয় বা এক অনুরোধে দুটো উত্তর দেয়, তা ধরা পড়ে', async () => {
  for (const reply of ['HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n', 'HTTP/1.1 400 Bad\r\nContent-Length: 0\r\n\r\nHTTP/1.1 404 No\r\nContent-Length: 0\r\n\r\n']) {
    const weak = net.createServer((s) => { s.on('error', () => {}); s.on('data', (d) => s.end(String(d).startsWith('GET /health') ? 'HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n' : reply)); });
    await new Promise((r) => { weak.listen(0, '127.0.0.1', r); });
    try {
      const log = quiet();
      expect(await run({ env: envFor(weak.address().port), log })).toBe(1);
      expect(log.lines.filter((l) => l.startsWith('❌'))).toHaveLength(CASES.length + 1);
    } finally { await new Promise((r) => { weak.close(r); }); }
  }
});

test('staging না হলে কোনো অনুরোধ যায় না', async () => {
  const hit = jest.fn();
  const s = net.createServer(hit);
  await new Promise((r) => { s.listen(0, '127.0.0.1', r); });
  try {
    expect(await run({ env: { ...envFor(s.address().port), APP_ENV: '' }, log: quiet() })).toBe(2);
    expect(hit).not.toHaveBeenCalled();
  } finally { await new Promise((r) => { s.close(r); }); }
});
