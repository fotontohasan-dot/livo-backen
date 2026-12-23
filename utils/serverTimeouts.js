// ধীরে ধীরে পাঠানো অনুরোধে সংযোগ আটকে না থাকে (উত্তর পাঠানোর সময়ের সীমা নয়)। সীমা পেরোলে Node ৪০৮ দিয়ে সংযোগ কাটে।
const HEADERS_TIMEOUT_MS = 30 * 1000;
const REQUEST_TIMEOUT_MS = 60 * 1000;

function applyServerTimeouts(server) {
  server.headersTimeout = HEADERS_TIMEOUT_MS;
  server.requestTimeout = REQUEST_TIMEOUT_MS;
  return server;
}

module.exports = { applyServerTimeouts, HEADERS_TIMEOUT_MS, REQUEST_TIMEOUT_MS };
