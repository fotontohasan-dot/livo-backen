// শুধু পরীক্ষায় (node -r): SSLCommerz-এর ঠিকানার অনুরোধ নিজের কম্পিউটারের নকল গেটওয়েতে (tests/parity/ipn.js)।
if (process.env.NODE_ENV === 'development' && process.env.SSLCZ_FAKE_PORT) {
  const real = globalThis.fetch;
  globalThis.fetch = (url, o) => real(String(url).replace(/^https:\/\/sandbox\.sslcommerz\.com/, `http://127.0.0.1:${process.env.SSLCZ_FAKE_PORT}`), o);
}
