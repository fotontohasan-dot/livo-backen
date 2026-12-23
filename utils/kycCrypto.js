// utils/kycCrypto.js
// KYC পরিচয়পত্রের নম্বর ও জন্মতারিখ: AES-256-GCM, শুধু KYC_ENCRYPTION_KEY দিয়ে (অন্য কোনো কী-তে নামে না)।
//
//   কী নেই/৩২ অক্ষরের কম → আগের মতো সাধারণ কলামে লেখা হয় (শুধু ডেভেলপমেন্ট/টেস্ট; production-এ কী ছাড়া সার্ভার ওঠে না)
//   কী আছে               → *_enc কলামে লেখা হয়, সাধারণ কলাম NULL; তালিকার জন্য শেষ ৪ অক্ষর আলাদা থাকে
// পড়া দুই অবস্থাতেই দুই রকম সারি বোঝে। কোন কী-তে লেখা তা প্রতি সারিতে enc_key_version-এ থাকে।
// মান কখনো লগে যায় না।
const crypto = require('crypto');

const ENV_KEY = 'KYC_ENCRYPTION_KEY';
const MIN_LENGTH = 32;
const FORMAT = 'k1';

const rawKey = () => String(process.env[ENV_KEY] || '').trim();
const isEnabled = () => rawKey().length >= MIN_LENGTH;
const aesKey = () => crypto.createHash('sha256').update(rawKey()).digest();

/** কী-র ছাপ (কী নয়): সারিটা এখনকার কী দিয়ে লেখা কি না মেলাতে */
function keyVersion() {
  if (!isEnabled()) return null;
  return `${FORMAT}-${crypto.createHmac('sha256', aesKey()).update('kyc-key-version').digest('hex').slice(0, 10)}`;
}

/** ইউজার ও কলামের নাম মানের সঙ্গে বাঁধা, তাই এক সারির মান অন্য সারিতে বসালে খোলে না */
const aad = (userId, field) => Buffer.from(`${userId}:${field}`);

function seal(value, userId, field) {
  const iv = crypto.randomBytes(12);
  const c = crypto.createCipheriv('aes-256-gcm', aesKey(), iv);
  c.setAAD(aad(userId, field));
  const body = Buffer.concat([c.update(String(value), 'utf8'), c.final()]);
  return [FORMAT, iv.toString('base64'), c.getAuthTag().toString('base64'), body.toString('base64')].join(':');
}

/** ভুল কী, বদলানো মান বা কী না থাকলে null */
function open(packed, userId, field) {
  if (!isEnabled()) return null;
  try {
    const [format, iv, tag, body] = String(packed).split(':');
    if (format !== FORMAT) return null;
    const d = crypto.createDecipheriv('aes-256-gcm', aesKey(), Buffer.from(iv, 'base64'), { authTagLength: 16 });
    d.setAAD(aad(userId, field));
    d.setAuthTag(Buffer.from(tag, 'base64'));
    return Buffer.concat([d.update(Buffer.from(body, 'base64')), d.final()]).toString('utf8');
  } catch (_) {
    return null;
  }
}

/** সেভ করার কলামগুলো। birthDate: 'YYYY-MM-DD' বা null */
function toColumns({ userId, documentNumber, birthDate }) {
  if (!isEnabled()) {
    return { document_number: documentNumber, date_of_birth: birthDate, document_number_enc: null, date_of_birth_enc: null, document_number_last4: null, enc_key_version: null };
  }
  const n = documentNumber === null || documentNumber === undefined ? null : String(documentNumber).trim();
  return {
    document_number: null,
    date_of_birth: null,
    document_number_enc: n === null ? null : seal(n, userId, 'document_number'),
    date_of_birth_enc: birthDate ? seal(birthDate, userId, 'date_of_birth') : null,
    document_number_last4: n !== null && n.length > 4 ? n.slice(-4) : null, // ছোট নম্বরের পুরোটা যেন না দেখা যায়
    enc_key_version: keyVersion()
  };
}

/**
 * সারির *_enc কলাম খুলে সাধারণ নামে বসায়, *_enc কলাম বাদ দেয়।
 * date_of_birth সাধারণ কলাম থেকে এলে 'YYYY-MM-DD' টেক্সট হতে হবে (to_char)।
 */
function readRow(row) {
  if (!row) return row;
  const { document_number_enc: numberEnc, date_of_birth_enc: birthEnc, ...out } = row;
  out.kyc_undecryptable = false;
  if (numberEnc) {
    out.document_number = open(numberEnc, row.user_id, 'document_number');
    if (out.document_number === null) out.kyc_undecryptable = true;
  }
  if (birthEnc) {
    out.date_of_birth = open(birthEnc, row.user_id, 'date_of_birth');
    if (out.date_of_birth === null) out.kyc_undecryptable = true;
  }
  return out;
}

/** SELECT-এর কলাম (alias সহ), যাতে সব পড়ার জায়গা একই তালিকা ব্যবহার করে */
const columns = (alias) => ['user_id', 'document_number', 'document_number_enc', 'date_of_birth_enc', 'document_number_last4']
  .map((c) => `${alias}.${c}`).concat(`to_char(${alias}.date_of_birth, 'YYYY-MM-DD') AS date_of_birth`).join(', ');

module.exports = { ENV_KEY, MIN_LENGTH, isEnabled, keyVersion, toColumns, readRow, columns };
