-- scripts/ledgerMismatch.sql
-- users.coins বনাম SUM(coin_transactions.amount) অমিল। শুধু পড়ে, কিছু বদলায় না।
-- নোট: যেসব ব্যালেন্স-বদল কখনো লেজারে লেখা হয়নি (উইথড্র ব্যাকফিলের আগে, বা অন্য পুরনো পথ),
-- সেগুলো এখানে অমিল হিসেবে আসবে। scripts/backfillWithdrawLedger.js --apply চালানোর পরে চালান।
SELECT u.id,
       u.username,
       u.coins                                   AS balance,
       COALESCE(SUM(ct.amount), 0)               AS ledger_sum,
       u.coins - COALESCE(SUM(ct.amount), 0)     AS difference
  FROM users u
  LEFT JOIN coin_transactions ct ON ct.user_id = u.id
 GROUP BY u.id, u.username, u.coins
HAVING u.coins <> COALESCE(SUM(ct.amount), 0)
 ORDER BY ABS(u.coins - COALESCE(SUM(ct.amount), 0)) DESC;
