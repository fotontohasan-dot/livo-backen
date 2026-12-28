// শুধু পরীক্ষায় (node -r): SSLCommerz-এর ঠিকানার অনুরোধ নিজের কম্পিউটারের নকল গেটওয়েতে (tests/parity/ipn.js)।
if (process.env.NODE_ENV === 'development' && process.env.SSLCZ_FAKE_PORT) {
  const real = globalThis.fetch;
  globalThis.fetch = (url, o) => real(String(url).replace(/^https:\/\/sandbox\.sslcommerz\.com/, `http://127.0.0.1:${process.env.SSLCZ_FAKE_PORT}`), o);
}
// Google লগইনের ঠিকানাও একই ভাবে (tests/parity/google.js)
if (process.env.NODE_ENV === 'development' && process.env.GOOGLE_FAKE_PORT) {
  const lib = require('google-auth-library'); const at = `http://127.0.0.1:${process.env.GOOGLE_FAKE_PORT}`; const Real = lib.OAuth2Client;
  class Fake extends Real { constructor(clientId, clientSecret, redirectUri) { super({ clientId, clientSecret, redirectUri, endpoints: { oauth2TokenUrl: `${at}/token`, oauth2FederatedSignonPemCertsUrl: `${at}/oauth2/v1/certs` } }); } }
  require.cache[require.resolve('google-auth-library')].exports = { ...lib, OAuth2Client: Fake };
}

// Telegram আর Brevo (ইমেইল): fakePosts.js-এর নকল সার্ভারে
if (process.env.NODE_ENV === 'development' && process.env.TELEGRAM_FAKE_PORT) {
  const real = globalThis.fetch; const at = `http://127.0.0.1:${process.env.TELEGRAM_FAKE_PORT}`;
  globalThis.fetch = (url, o) => real(String(url).replace(/^https:\/\/api\.telegram\.org|^https:\/\/api\.brevo\.com/, at), o);
}
// অ্যাডমিনের ইন্টিগ্রেশন তালিকা পরিবেশের মানের ক্রমে হয়; Rust নামের ক্রমে দেখায়
for (const k of Object.keys(process.env).filter((k) => k.startsWith('WALLET_CALLBACK_')).sort()) { const v = process.env[k]; delete process.env[k]; process.env[k] = v; }
// পুরনো Node খালি উত্তরের (Content-Length: 0, যেমন JSON চাওয়া অনুরোধের redirect) হেডার সেশন ডাটাবেসে লেখার আগেই পাঠিয়ে দিত
// (express-session-এর write('')), তাই টেস্ট কখনো কখনো লেখার আগের সেশন পড়ত। বডিওয়ালা উত্তরের মতো এটাও লেখা শেষ হলে যায়; উত্তর একই থাকে।
{
  const { ServerResponse } = require('http'); const write = ServerResponse.prototype.write;
  ServerResponse.prototype.write = function (chunk, ...rest) { return chunk != null && chunk.length === 0 && String(this.getHeader('content-length')) === '0' ? true : write.call(this, chunk, ...rest); };
}
