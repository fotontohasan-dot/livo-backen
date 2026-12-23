// utils/maskId.js — তালিকায় দেখানোর জন্য: শুধু শেষ ৪ অক্ষর; ৪ বা কম হলে পুরোটাই ঢাকা।
function maskLast4(value) {
  const s = value === null || value === undefined ? '' : String(value).trim();
  if (!s) return '';
  return s.length <= 4 ? '••••' : `••••${s.slice(-4)}`;
}
/** 'YYYY-MM-DD' → '••••-MM-DD' (বছর ঢাকা, শেষ ৪ অঙ্ক দেখা যায়) */
function maskBirthDate(value) {
  const m = /^\d{4}-(\d{2}-\d{2})$/.exec(String(value || ''));
  return m ? `••••-${m[1]}` : '';
}
module.exports = { maskLast4, maskBirthDate };
