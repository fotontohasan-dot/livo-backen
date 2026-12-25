// services/casinoLedger.js
// provider_transactions থেকে বাজি ও জয়ের অঙ্ক — বাজির ইতিহাস আর অ্যাডমিনের লাভ-লস দুই জায়গায় একই নিয়ম।
//   • বাতিল, ফেরত বা ব্যর্থ লেনদেন কোথাও গোনা হয় না (বাজি বা জয়, দুটোই)
//   • দেওয়া জয় প্রোভাইডার ফেরত নিলে (DB Live 'adjust', Panda bizType 5, eSports type 3/8) সেটা নতুন বাজি নয়, জয় থেকে বাদ
//   • Panda-র বাতিল বাজির ফেরত (bizType 3) জয় নয়, বাজি থেকে বাদ
const LIVE_ROW = `pt.status NOT IN ('cancelled','rolled_back','reversed')`;
const TAKE_BACK = `(pt.type = 'adjust'
  OR (pt.type = 'debit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '1') <> '1')
  OR (pt.type = 'debit' AND pt.provider = 'db_esports' AND COALESCE(pt.raw_payload->>'type', '1') <> '1'))`;
const REFUND = `(pt.type = 'credit' AND pt.provider = 'panda_sports' AND COALESCE(pt.raw_payload->>'bizType', '2') = '3')`;
const IS_BET = `(pt.type IN ('debit','bet') AND NOT ${TAKE_BACK})`;
const IS_WIN = `(pt.type IN ('credit','win') AND NOT ${REFUND})`;

/** SUM-এর ভেতরে বসানোর অঙ্ক (টেবিলের নাম pt) */
const STAKE = `CASE WHEN NOT (${LIVE_ROW}) THEN 0 WHEN ${IS_BET} THEN pt.amount WHEN ${REFUND} THEN -pt.amount ELSE 0 END`;
const WIN = `CASE WHEN NOT (${LIVE_ROW}) THEN 0 WHEN ${IS_WIN} THEN pt.amount WHEN ${TAKE_BACK} THEN -pt.amount ELSE 0 END`;
const TYPES = `pt.type IN ('debit','bet','credit','win','adjust')`;

module.exports = { LIVE_ROW, IS_BET, IS_WIN, STAKE, WIN, TYPES };
