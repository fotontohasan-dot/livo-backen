// services/securityResetGuard.js
// একজন ইউজারের রিসেট কোড দেখা এবং তার PIN রিসেট / হোল্ড তোলা — দুটো আলাদা স্টাফের কাজ (super_admin-ও)।
// কে কোনটা করেছে security_reset_actions-এ থাকে; উল্টো ধরনের কাজ আগে করা থাকলে false।
const CODE_VIEWED = 'code_viewed';
const PIN_RESET = 'pin_reset';
const HOLD_CLEARED = 'hold_cleared';
const CONFLICTS = {
  [CODE_VIEWED]: [PIN_RESET, HOLD_CLEARED],
  [PIN_RESET]: [CODE_VIEWED],
  [HOLD_CLEARED]: [CODE_VIEWED]
};

/** client = চলমান ট্রানজ্যাকশন। কাজটা লিখে রাখে; false হলে কলার ROLLBACK করবে। */
async function claim(client, { userId, adminId, action }) {
  // একই ইউজারের দুটো কাজ একসাথে এলে একটার পরে আরেকটা
  await client.query('SELECT pg_advisory_xact_lock(hashtext($1))', [`security-reset:${userId}`]);
  const clash = await client.query(
    `SELECT 1 FROM security_reset_actions WHERE user_id = $1 AND admin_id = $2 AND action = ANY($3)
     UNION ALL
     SELECT 1 FROM password_reset_requests WHERE user_id = $1 AND revealed_by = $2 AND 'code_viewed' = ANY($3)
     LIMIT 1`,
    [userId, adminId, CONFLICTS[action]]
  );
  if (clash.rowCount) return false;
  await client.query(
    'INSERT INTO security_reset_actions (user_id, admin_id, action) VALUES ($1, $2, $3)', [userId, adminId, action]);
  return true;
}

module.exports = { CODE_VIEWED, PIN_RESET, HOLD_CLEARED, claim };
