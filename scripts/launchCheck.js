// লঞ্চের আগে সার্ভারের Shell-এ: npm run check:launch
// যেসব আবশ্যক সেটিং নেই তাদের শুধু নাম দেখায়, কোনো মান নয়। কিছু বাকি থাকলে exit 1।
require('dotenv').config({ quiet: true });
const { missingForLaunch } = require('../services/securityStatus');

const missing = missingForLaunch();
if (missing.length) {
  console.log(`🔴 প্রোডাকশনের নিরাপত্তা অসম্পূর্ণ। বাকি: ${missing.join(', ')}`);
  process.exit(1);
}
console.log('✅ Production Security সম্পূর্ণ: আবশ্যক সব সেটিং আছে।');
process.exit(0);
