// utils/walletKind.js
// bank_cards.wallet_kind ('ewallet' | 'crypto') বনাম bank_name মিল যাচাই — শুধু-পড়া, কোনো I/O নেই।
// views/profile/cards.ejs-এর kind-toggle ক্রিপ্টোতে "USDT (TRC20)", "USDT (BEP20)", "Bitcoin" পাঠায়;
// e-wallet-এ bKash / Nagad / Rocket / Upay / Bank Account / Local Bank।

// ক্রিপ্টো-ধরনের নাম চেনার প্যাটার্ন (বড়/ছোট হাতের অক্ষর নির্বিশেষে)।
const CRYPTO_NAME_RE = /usdt|tether|bitcoin|\bbtc\b|ethereum|\beth\b|litecoin|\bltc\b|trc-?20|bep-?20|erc-?20|crypto/i;
// scripts/countWrongWalletKind.js-এর SQL-এর জন্য একই উৎস (Postgres ~* সিনট্যাক্সে)।
const CRYPTO_NAME_SQL_RE = 'usdt|tether|bitcoin|\\mbtc\\M|ethereum|\\meth\\M|litecoin|\\mltc\\M|trc-?20|bep-?20|erc-?20|crypto';

function isCryptoName(bankName) {
  return typeof bankName === 'string' && CRYPTO_NAME_RE.test(bankName);
}

// true = মিলেছে। bank_name স্ট্রিং না হলে (অ্যারে/অবজেক্ট/অনুপস্থিত) মেলেনি ধরা হয়।
function walletKindMatchesName(walletKind, bankName) {
  if (typeof bankName !== 'string' || bankName.trim() === '') return false;
  if (walletKind === 'crypto') return isCryptoName(bankName);
  if (walletKind === 'ewallet') return !isCryptoName(bankName);
  return false;
}

/** সেভ করা কার্ড থেকে payment_requests.method */
function payoutMethod(card) {
  if (card.wallet_kind === 'crypto') return 'crypto';
  const name = String(card.bank_name || '').toLowerCase();
  return ['bkash', 'nagad', 'rocket', 'upay'].find((m) => name.includes(m)) || 'bank';
}

module.exports = { payoutMethod, isCryptoName, walletKindMatchesName, CRYPTO_NAME_RE, CRYPTO_NAME_SQL_RE };
