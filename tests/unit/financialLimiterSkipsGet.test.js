// ডিপোজিট/উইথড্র পেজ নিজেই প্রতি ১৫ সেকেন্ডে GET পোল করে (নাম্বারের তালিকা, টার্নওভার স্ট্যাটাস)।
// financialLimiter (২০/১৫মি) GET-ও গুনলে ৫ মিনিট পেজ খোলা রাখলেই ইউজার "অনেকবার চেষ্টা করেছেন" দেখত
// (১৮ ডিসেম্বর, মালিকের রিপোর্ট)। নিয়ম: পেজ দেখা/পোল কখনো আটকাবে না, শুধু সাবমিট (POST) গোনা হবে।
const fs = require('fs');
const path = require('path');

const app = fs.readFileSync(path.join(__dirname, '../../app.js'), 'utf8');

test('financialLimiter GET/HEAD গোনে না, সীমা (২০/১৫মি) অপরিবর্তিত', () => {
  const block = app.split('const financialLimiter = rateLimit({')[1].split('});')[0];
  expect(block).toMatch(/skip: \(req\) => req\.method === 'GET' \|\| req\.method === 'HEAD'/);
  expect(block).toMatch(/max: 20,/);
});
