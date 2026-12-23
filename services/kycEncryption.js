// services/kycEncryption.js
// পুরনো (সাধারণ টেক্সট) KYC সারি ব্যাচে ব্যাচে এনক্রিপ্ট করে — অ্যাডমিন সেটিংস পেজের বোতাম থেকে।
const { pool } = require('../db');
const kyc = require('../utils/kycCrypto');

const BATCH = 200;
const PLAIN = '(document_number IS NOT NULL OR date_of_birth IS NOT NULL)';

/** শুধু সংখ্যা, কোনো মান নয় */
async function counts(db = pool) {
  const r = (await db.query(
    `SELECT COUNT(*)::int AS total,
            COUNT(*) FILTER (WHERE ${PLAIN})::int AS plain,
            COUNT(*) FILTER (WHERE enc_key_version IS NOT NULL)::int AS encrypted,
            COUNT(*) FILTER (WHERE enc_key_version IS NOT NULL AND enc_key_version IS DISTINCT FROM $1)::int AS other_key
       FROM kyc_requests`, [kyc.keyVersion()])).rows[0];
  return { enabled: kyc.isEnabled(), ...r };
}

/**
 * এক চাপে সর্বোচ্চ BATCH সারি, একটাই ট্রানজেকশনে। বারবার চালানো নিরাপদ: এনক্রিপ্ট হওয়া সারি আর ধরা হয় না।
 * @returns {Promise<{ok:boolean, reason?:'no_key'|'other_key', done:number, remaining?:number}>}
 */
async function encryptBatch({ limit = BATCH } = {}) {
  if (!kyc.isEnabled()) return { ok: false, reason: 'no_key', done: 0 };
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    // অন্য কী-তে লেখা সারি থাকলে কী বদলে গেছে বা ভুল বসেছে; মিশিয়ে ফেলার আগে থামা
    if ((await counts(client)).other_key > 0) {
      await client.query('ROLLBACK');
      return { ok: false, reason: 'other_key', done: 0 };
    }
    const rows = (await client.query(
      `SELECT id, user_id, document_number, to_char(date_of_birth, 'YYYY-MM-DD') AS date_of_birth
         FROM kyc_requests WHERE ${PLAIN} ORDER BY id LIMIT $1 FOR UPDATE SKIP LOCKED`, [limit])).rows;
    for (const row of rows) {
      const c = kyc.toColumns({ userId: row.user_id, documentNumber: row.document_number, birthDate: row.date_of_birth });
      // সাধারণ মান মোছার আগে খুলে মিলিয়ে দেখা
      const back = kyc.readRow({ ...c, user_id: row.user_id });
      const number = row.document_number === null ? null : row.document_number.trim();
      if (back.kyc_undecryptable || back.document_number !== number || back.date_of_birth !== row.date_of_birth) throw new Error('round-trip check failed');
      await client.query(
        `UPDATE kyc_requests SET document_number = NULL, date_of_birth = NULL, document_number_enc = $2, date_of_birth_enc = $3,
                document_number_last4 = $4, enc_key_version = $5 WHERE id = $1`,
        [row.id, c.document_number_enc, c.date_of_birth_enc, c.document_number_last4, c.enc_key_version]);
    }
    const remaining = (await counts(client)).plain;
    await client.query('COMMIT');
    return { ok: true, done: rows.length, remaining };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
}

module.exports = { BATCH, counts, encryptBatch };
