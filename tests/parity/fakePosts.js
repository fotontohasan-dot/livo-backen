// tests/parity/fakePosts.js
// Telegram-এর Bot API ও Brevo-র নকল সার্ভার (পোর্ট 4293): কে কী পাঠাল লিখে রাখে; answers-এ বসানো থাকলে সেই উত্তর দেয়।
const http = require('http');
const log = []; const answers = {}; // method → [{ status, body }]
function start() {
  const server = http.createServer((req, res) => {
    const c = []; req.on('data', (d) => c.push(d)); req.on('end', () => {
      const m = /^\/bot([^/]+)\/(\w+)$/.exec(req.url); const method = m ? m[2] : 'email'; const body = JSON.parse(Buffer.concat(c).toString() || '{}'); const good = m ? m[1] === process.env.TELEGRAM_BOT_TOKEN : req.url === '/v3/smtp/email' && req.headers['api-key'] === process.env.BREVO_API_KEY;
      log.push({ method, body, good }); const a = (answers[method] || []).shift() || { status: m ? 200 : 201, body: m ? { ok: true, result: { message_id: log.length, username: 'parity_bot' } } : { messageId: '<1@parity>' } }; res.writeHead(a.status, { 'content-type': 'application/json' }); res.end(JSON.stringify(a.body));
    });
  });
  return new Promise((r) => { server.listen(Number(process.env.TELEGRAM_FAKE_PORT), '127.0.0.1', () => r(server)); });
}
module.exports = { log, answers, start };
