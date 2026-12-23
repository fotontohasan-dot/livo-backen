// server.js যে সময়সীমা বসায় সেটা লিখে রাখে, তারপর ৬০ ভাগের এক ভাগ করে (৩০ সেকেন্ড → ৫০০ms) — টেস্ট দ্রুত শেষ করতে।
const http = require('node:http');
const listen = http.Server.prototype.listen;
http.Server.prototype.listen = function patched(...args) {
  console.log(`TIMEOUTS headers=${this.headersTimeout} request=${this.requestTimeout}`);
  this.headersTimeout /= 60;
  this.requestTimeout /= 60;
  this.connectionsCheckingInterval = 50;
  return listen.apply(this, args);
};
