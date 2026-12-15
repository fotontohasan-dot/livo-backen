-- আগের /sslcommerz/success বাগে ভুলভাবে rejected হয়ে থাকতে পারে এমন ডিপোজিটের তালিকা।
-- শুধু পড়ে (read-only), কোনো সারি বদলায় না।
-- সতর্কতা: তালিকায় থাকা মানেই টাকা কাটা গেছে তা নয়। প্রতিটা tran_id SSLCommerz প্যানেলে মিলিয়ে নিন।
BEGIN TRANSACTION READ ONLY;

SELECT id, user_id, amount, want_bonus, gateway_tran_id, gateway_val_id,
       gateway_response, created_at, updated_at
FROM payment_requests
WHERE status = 'rejected'
  AND gateway_tran_id IS NOT NULL
  AND gateway_val_id IS NOT NULL
ORDER BY created_at DESC;

COMMIT;
