// utils/withTransaction.js — fn(client) একটাই ট্রানজ্যাকশনে; ত্রুটি হলে ROLLBACK করে ত্রুটিটাই ফেরত।
const { pool } = require('../db');

async function withTransaction(fn) {
  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const result = await fn(client);
    await client.query('COMMIT');
    return result;
  } catch (err) {
    await client.query('ROLLBACK').catch(() => {});
    throw err;
  } finally {
    client.release();
  }
}

module.exports = { withTransaction };
