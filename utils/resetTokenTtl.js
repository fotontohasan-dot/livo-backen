// পাসওয়ার্ড রিসেট লিংকের মেয়াদ (মিনিট)। RESET_TOKEN_TTL_MINUTES দিয়ে বদলানো যায়;
// ডিফল্ট ১৫, আর ৫–৬০ মিনিটের বাইরে গেলে সীমায় আটকে দেওয়া হয় — ভুল কনফিগে লিংক
// কয়েক ঘণ্টা/দিন বৈধ থেকে যাবে না, আবার এত ছোটও হবে না যে ইমেইল পৌঁছানোর আগেই মরে যায়।
const DEFAULT_MINUTES = 15;
const MIN_MINUTES = 5;
const MAX_MINUTES = 60;

function resetTokenTtlMinutes() {
  const n = Math.floor(Number(process.env.RESET_TOKEN_TTL_MINUTES));
  if (!Number.isFinite(n) || n <= 0) return DEFAULT_MINUTES;
  return Math.min(MAX_MINUTES, Math.max(MIN_MINUTES, n));
}

module.exports = { resetTokenTtlMinutes, DEFAULT_MINUTES, MIN_MINUTES, MAX_MINUTES };
