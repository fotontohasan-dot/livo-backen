const crypto = require('crypto');
/** খালি একটা নম্বর। শুধু এলোমেলো নিলে অনেক ইউজারের টেস্টে মাঝে মাঝে দুজনের একই হতো (users_phone_key) */
module.exports = async (q, start = '017') => {
  for (;;) {
    const phone = `${start}${String(crypto.randomInt(1e8)).padStart(8, '0')}`;
    if (!(await q('SELECT 1 FROM users WHERE phone = $1', [phone])).rows.length) return phone;
  }
};
