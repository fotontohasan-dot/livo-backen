//! টাকার পূর্ণ হিসাব মেলানো: ব্যালেন্স, খাতা, ডিপোজিট, উইথড্র, বোনাস, বাজি, কমিশন, এজেন্ট, গেমে টাকা নেওয়া-আনা।
//! শুধু পড়ে। ট্রানজ্যাকশনটাই READ ONLY, তাই ভুলেও কোনো টাকার সারি বদলাতে পারে না।
//! নজরদারির দৈনিক যাচাই (vigil.rs) শুধু নতুন অমিল ধরে; এটা আগে থেকে থাকা অমিলও দেখায়।
use serde_json::Value;
use std::sync::Arc;

use crate::db::{Db, Noted};
use crate::pg::{first, rows};
use crate::wire::Event;

/// (নাম, অমিলের সারি আনার SQL)। প্রতিটা SQL দেয়: id, amount (কত টাকার অমিল), at (কবেকার)
/// `req` = বিবরণের (#নম্বর)-সহ ডিপোজিট ও উইথড্রর খাতার সারি
const CHECKS: [(&str, &str); 23] = [
    (
        "ইউজারের ব্যালেন্স ≠ খাতার যোগফল",
        "SELECT u.id, COALESCE(u.coins, 0) - COALESCE(t.total, 0) AS amount, t.at FROM users u
           LEFT JOIN (SELECT user_id, SUM(amount) AS total, MAX(created_at) AS at FROM coin_transactions GROUP BY user_id) t ON t.user_id = u.id
          WHERE COALESCE(u.coins, 0) <> COALESCE(t.total, 0)",
    ),
    ("ব্যালেন্স শূন্যের নিচে", "SELECT id, coins AS amount, NULL::timestamp AS at FROM users WHERE coins < 0"),
    (
        "অনুমোদিত ডিপোজিট, খাতায় জমা নেই",
        "SELECT p.id, p.amount, p.created_at AS at FROM payment_requests p WHERE p.type = 'deposit' AND p.status IN ('approved', 'reversed') AND NOT EXISTS (SELECT 1 FROM req c WHERE c.type = 'deposit' AND c.req = p.id)",
    ),
    ("এক ডিপোজিট একাধিকবার জমা", "SELECT req AS id, SUM(amount) - MAX(amount) AS amount, MAX(created_at) AS at FROM req WHERE type = 'deposit' GROUP BY req HAVING COUNT(*) > 1"),
    (
        "ডিপোজিটের টাকা বা ইউজার খাতায় আলাদা",
        "SELECT p.id, c.amount - p.amount AS amount, c.created_at AS at FROM payment_requests p JOIN req c ON c.type = 'deposit' AND c.req = p.id WHERE p.type = 'deposit' AND (c.amount <> p.amount OR c.user_id <> p.user_id)",
    ),
    (
        "অনুমোদন ছাড়া ডিপোজিট জমা",
        "SELECT c.req AS id, c.amount, c.created_at AS at FROM req c LEFT JOIN payment_requests p ON p.id = c.req AND p.type = 'deposit' WHERE c.type = 'deposit' AND COALESCE(p.status, '') NOT IN ('approved', 'reversed')",
    ),
    (
        "একই TrxID-তে একাধিক ডিপোজিট অনুমোদিত",
        "SELECT MAX(id) AS id, SUM(amount) - MIN(amount) AS amount, MAX(created_at) AS at FROM payment_requests
          WHERE type = 'deposit' AND status = 'approved' AND TRIM(COALESCE(transaction_id, '')) <> '' GROUP BY UPPER(TRIM(transaction_id)) HAVING COUNT(*) > 1",
    ),
    ("এক ডিপোজিটে একাধিক বোনাস", "SELECT req AS id, SUM(amount) - MAX(amount) AS amount, MAX(created_at) AS at FROM req WHERE type = 'deposit_bonus' GROUP BY req HAVING COUNT(*) > 1"),
    (
        "রিভার্স করা ডিপোজিটে কাটা টাকা মেলে না",
        "SELECT p.id, COALESCE(r.deducted_deposit + r.deducted_bonus, 0) - COALESCE(c.cut, 0) AS amount, p.updated_at AS at FROM payment_requests p LEFT JOIN deposit_reversals r ON r.deposit_id = p.id
           LEFT JOIN (SELECT req, -SUM(amount) AS cut FROM req WHERE type IN ('deposit_reversal', 'bonus_forfeit') GROUP BY req) c ON c.req = p.id
          WHERE p.type = 'deposit' AND p.status = 'reversed' AND (r.id IS NULL OR r.deducted_deposit + r.deducted_bonus <> COALESCE(c.cut, 0))",
    ),
    (
        "উইথড্রর টাকা খাতায় কাটা নেই",
        "SELECT p.id, p.amount, p.created_at AS at FROM payment_requests p WHERE p.type = 'withdraw' AND NOT EXISTS (SELECT 1 FROM req c WHERE c.type = 'withdraw_request' AND c.req = p.id)",
    ),
    (
        "উইথড্র দুবার কাটা, বা টাকা কি ইউজার আলাদা",
        "SELECT p.id, SUM(c.amount) + p.amount AS amount, MAX(c.created_at) AS at FROM payment_requests p JOIN req c ON c.type = 'withdraw_request' AND c.req = p.id
          WHERE p.type = 'withdraw' GROUP BY p.id HAVING COUNT(*) > 1 OR SUM(c.amount) <> -p.amount OR BOOL_OR(c.user_id <> p.user_id)",
    ),
    (
        // প্যানেল থেকে বাতিলের ফেরতে অনুরোধের নম্বর থাকে না, তাই ইউজার ধরে
        "বাতিল উইথড্র ≠ ফেরত (ইউজার)",
        "SELECT COALESCE(p.user_id, c.user_id) AS id, COALESCE(c.total, 0) - COALESCE(p.total, 0) AS amount, COALESCE(c.at, p.at) AS at
           FROM (SELECT user_id, SUM(amount) AS total, MAX(updated_at) AS at FROM payment_requests WHERE type = 'withdraw' AND status IN ('rejected', 'cancelled') GROUP BY user_id) p
           FULL JOIN (SELECT user_id, SUM(amount) AS total, MAX(created_at) AS at FROM coin_transactions WHERE type = 'withdraw_refund' GROUP BY user_id) c ON c.user_id = p.user_id
          WHERE COALESCE(c.total, 0) <> COALESCE(p.total, 0)",
    ),
    (
        // ref_bet_id আসার আগের বাজির সারিতে নম্বর নেই
        "বাজির টাকা খাতায় কাটা নেই",
        "SELECT b.id, b.stake::numeric AS amount, b.created_at AS at FROM bets b WHERE b.is_demo IS NOT TRUE AND b.id >= (SELECT MIN(ref_bet_id) FROM coin_transactions WHERE type IN ('bet', 'lay_bet'))
            AND NOT EXISTS (SELECT 1 FROM coin_transactions c WHERE c.ref_bet_id = b.id AND c.type IN ('bet', 'lay_bet'))",
    ),
    (
        "বাজির ফল খাতায় নেই বা একাধিক",
        "SELECT b.id, b.stake::numeric AS amount, b.settled_at::timestamp AS at FROM bets b WHERE b.is_demo IS NOT TRUE AND b.status IN ('won', 'lost', 'void') AND b.id >= (SELECT MIN(ref_bet_id) FROM coin_transactions WHERE type IN ('bet', 'lay_bet'))
            AND (SELECT COUNT(*) FROM coin_transactions c WHERE c.ref_bet_id = b.id AND c.type NOT IN ('bet', 'lay_bet')) <> 1",
    ),
    (
        "চলতি বাজিতে আগেই টাকা দেওয়া",
        "SELECT b.id, c.amount, c.created_at AS at FROM bets b JOIN coin_transactions c ON c.ref_bet_id = b.id AND c.type NOT IN ('bet', 'lay_bet') WHERE b.status = 'pending'",
    ),
    (
        "জেতা বাজির টাকা ঠিক নয়",
        "SELECT b.id, c.amount - w.due AS amount, c.created_at AS at FROM bets b JOIN coin_transactions c ON c.ref_bet_id = b.id AND c.type IN ('bet_win', 'lay_win')
           CROSS JOIN LATERAL (SELECT CASE WHEN c.type = 'lay_win' THEN (b.stake + b.liability)::numeric ELSE FLOOR(b.stake * b.odd) END AS due) w WHERE ABS(c.amount - w.due) > 1",
    ),
    (
        "জেতা বা বাতিল অ্যাকুমুলেটর ≠ খাতা (ইউজার)",
        "SELECT COALESCE(a.user_id, c.user_id) AS id, (COALESCE(c.n, 0) - COALESCE(a.n, 0))::numeric AS amount, c.at
           FROM (SELECT user_id, COUNT(*) AS n FROM accumulators WHERE status IN ('won', 'void') GROUP BY user_id) a
           FULL JOIN (SELECT user_id, COUNT(*) AS n, MAX(created_at) AS at FROM coin_transactions WHERE type IN ('accumulator_win', 'accumulator_void') GROUP BY user_id) c ON c.user_id = a.user_id
          WHERE COALESCE(c.n, 0) <> COALESCE(a.n, 0)",
    ),
    (
        "রেফারেল কমিশন ও বোনাস ≠ খাতা (ইউজার)",
        "SELECT COALESCE(r.id, c.id) AS id, COALESCE(c.total, 0) - COALESCE(r.total, 0) AS amount, COALESCE(c.at, r.at) AS at
           FROM (SELECT earner_id AS id, SUM(amount) AS total, MAX(created_at) AS at FROM referral_commissions WHERE reason IN ('first_deposit', 'commission', 'loss_commission') GROUP BY earner_id) r
           FULL JOIN (SELECT user_id AS id, SUM(amount) AS total, MAX(created_at) AS at FROM coin_transactions WHERE type IN ('referral_bonus', 'referral_commission') GROUP BY user_id) c ON c.id = r.id
          WHERE COALESCE(c.total, 0) <> COALESCE(r.total, 0)",
    ),
    (
        "এজেন্টের ব্যালেন্স ≠ এজেন্টের খাতা",
        "SELECT a.id, a.balance - COALESCE(l.total, 0) AS amount, l.at FROM agents a LEFT JOIN (SELECT agent_id, SUM(CASE WHEN kind IN ('admin_credit', 'user_debit') THEN amount ELSE -amount END) AS total, MAX(created_at)::timestamp AS at FROM agent_ledger GROUP BY agent_id) l ON l.agent_id = a.id
          WHERE a.balance <> COALESCE(l.total, 0)",
    ),
    (
        "এজেন্টের দেওয়া-নেওয়া ≠ ইউজারের খাতা",
        "SELECT COALESCE(l.user_id, c.user_id) AS id, COALESCE(c.total, 0) - COALESCE(l.total, 0) AS amount, COALESCE(c.at, l.at) AS at
           FROM (SELECT user_id, SUM(CASE WHEN kind = 'user_credit' THEN amount ELSE -amount END) AS total, MAX(created_at)::timestamp AS at FROM agent_ledger WHERE kind IN ('user_credit', 'user_debit') AND user_id IS NOT NULL GROUP BY user_id) l
           FULL JOIN (SELECT user_id, SUM(amount) AS total, MAX(created_at) AS at FROM coin_transactions WHERE type IN ('agent_credit', 'agent_debit') GROUP BY user_id) c ON c.user_id = l.user_id
          WHERE COALESCE(c.total, 0) <> COALESCE(l.total, 0)",
    ),
    (
        "গেমে টাকা নেওয়া-আনা ≠ খাতা",
        "SELECT t.id, COALESCE(c.total, 0) - t.due AS amount, t.at
           FROM (SELECT id, transfer_no, created_at::timestamp AS at, (CASE WHEN local_debited THEN -amount ELSE 0 END) + (CASE WHEN local_credited THEN amount ELSE 0 END) AS due FROM live_wallet_transfers
                 UNION ALL SELECT id, transfer_no, created_at::timestamp, (CASE WHEN local_debited THEN -amount ELSE 0 END) + (CASE WHEN local_credited THEN amount ELSE 0 END) FROM dbg_transfers) t
           LEFT JOIN (SELECT substring(description FROM '\\(([^()]+)\\)$') AS no, SUM(amount) AS total FROM coin_transactions WHERE type IN ('live_casino_transfer_in', 'live_casino_transfer_out', 'live_casino_refund', 'dbg_transfer_in', 'dbg_transfer_out', 'dbg_refund') GROUP BY 1) c ON c.no = t.transfer_no
          WHERE COALESCE(c.total, 0) <> t.due",
    ),
    (
        "গেমের লেনদেন ১ ঘণ্টার বেশি ঝুলে আছে",
        "SELECT id, amount, created_at::timestamp AS at FROM live_wallet_transfers WHERE status IN ('pending', 'unknown', 'manual_review') AND created_at < NOW() - INTERVAL '1 hour'
         UNION ALL SELECT id, amount, created_at::timestamp FROM dbg_transfers WHERE status IN ('pending', 'unknown', 'manual_review') AND created_at < NOW() - INTERVAL '1 hour'",
    ),
    ("ডিপোজিট বা উইথড্র ২৪ ঘণ্টার বেশি অপেক্ষায়", "SELECT id, amount, created_at AS at FROM payment_requests WHERE status = 'pending' AND created_at < NOW() - INTERVAL '24 hours'"),
];
const REQ: &str = r"WITH req AS MATERIALIZED (SELECT user_id, type, amount, created_at, substring(description FROM '\(#([0-9]{1,9})\)$')::int AS req FROM coin_transactions
   WHERE type IN ('deposit', 'deposit_bonus', 'deposit_reversal', 'bonus_forfeit', 'withdraw_request') AND description ~ '\(#[0-9]{1,9}\)$')";

const TOTALS: &str = "SELECT (SELECT COUNT(*) FROM users)::text AS users, (SELECT COALESCE(SUM(coins), 0) FROM users)::text AS coins,
  c.n::text AS ledger_rows, c.total::text AS ledger, c.deposit::text AS ledger_deposit, c.bonus::text AS bonus, c.referral::text AS referral,
  p.deposit::text AS deposit, p.deposits::text AS deposits, p.withdraw::text AS withdraw, p.withdraws::text AS withdraws, p.waiting::text AS waiting, p.refused::text AS refused
  FROM (SELECT COUNT(*) AS n, COALESCE(SUM(amount), 0) AS total, COALESCE(SUM(amount) FILTER (WHERE type = 'deposit'), 0) AS deposit, COALESCE(SUM(amount) FILTER (WHERE type = 'deposit_bonus'), 0) AS bonus,
          COALESCE(SUM(amount) FILTER (WHERE type IN ('referral_bonus', 'referral_commission')), 0) AS referral FROM coin_transactions) c,
       (SELECT COALESCE(SUM(amount) FILTER (WHERE type = 'deposit' AND status IN ('approved', 'reversed')), 0) AS deposit, COUNT(*) FILTER (WHERE type = 'deposit' AND status IN ('approved', 'reversed')) AS deposits,
          COALESCE(SUM(amount) FILTER (WHERE type = 'withdraw' AND status = 'approved'), 0) AS withdraw, COUNT(*) FILTER (WHERE type = 'withdraw' AND status = 'approved') AS withdraws,
          COUNT(*) FILTER (WHERE status = 'pending') AS waiting, COUNT(*) FILTER (WHERE status IN ('rejected', 'cancelled')) AS refused FROM payment_requests) p";

/// (অমিলগুলো, যোগফলগুলো)
async fn look(pool: &Arc<Db>) -> Result<(Vec<(String, String)>, Vec<(String, String)>), String> {
    let mut db = pool.get().await.ok_or("ডাটাবেস সংযোগ পাওয়া যায়নি")?;
    // একটাই মুহূর্তের ছবি, আর লেখার অনুমতি নেই
    let tx = db.build_transaction().isolation_level(tokio_postgres::IsolationLevel::RepeatableRead).read_only(true).start().await.noted().ok_or("ডাটাবেস")?;
    let mut bad = Vec::new();
    for (name, sql) in CHECKS {
        let sql = format!("{REQ} SELECT COUNT(*)::text AS n, COALESCE(SUM(ABS(amount)), 0)::text AS total, TO_CHAR(MAX(at), 'YYYY-MM-DD') AS last, ARRAY_TO_STRING((ARRAY_AGG(id ORDER BY ABS(amount) DESC, id))[1:5], ', #') AS ids FROM ({sql}) x");
        let r = rows(&*tx, &sql, &[]).await.and_then(|r| r.into_iter().next()).ok_or_else(|| format!("পড়া যায়নি: {name}"))?;
        let t = |k: &str| r[k].as_str().unwrap_or("").to_string();
        if t("n") != "0" {
            let last = Some(t("last")).filter(|l| !l.is_empty()).map_or(String::new(), |l| format!(", শেষটা {l}"));
            bad.push((name.to_string(), format!("{}টা, মোট {}{last} (#{})", t("n"), t("total"), t("ids"))));
        }
    }
    let t = first(&*tx, TOTALS, &[]).await.filter(Value::is_object).ok_or("যোগফল পড়া যায়নি")?;
    let g = |k: &str| t[k].as_str().unwrap_or("?").to_string();
    let sums = vec![
        ("ইউজার".into(), g("users")),
        ("সব ব্যালেন্সের যোগফল".into(), g("coins")),
        ("খাতার যোগফল".into(), format!("{} ({} সারি)", g("ledger"), g("ledger_rows"))),
        ("অনুমোদিত ডিপোজিট".into(), format!("{} ({}টা), খাতায় {}", g("deposit"), g("deposits"), g("ledger_deposit"))),
        ("অনুমোদিত উইথড্র".into(), format!("{} ({}টা)", g("withdraw"), g("withdraws"))),
        ("ডিপোজিট বোনাস; রেফারেল".into(), format!("{}; {}", g("bonus"), g("referral"))),
        ("অপেক্ষায়; বাতিল".into(), format!("{}টা; {}টা", g("waiting"), g("refused"))),
    ];
    Ok((bad, sums))
}
fn lines(v: &[(String, String)]) -> String {
    v.iter().map(|(a, b)| format!("{a}: {b}")).collect::<Vec<_>>().join("; ")
}
/// দিনে একবার। Telegram-এ যায় প্রথমবার, আর অমিলের তালিকা আগেরবারের চেয়ে বদলালে; প্রতিদিন একই খবর নয়
pub async fn audit(pool: &Arc<Db>) -> Result<String, String> {
    let (bad, sums) = look(pool).await?;
    let head = if bad.is_empty() { format!("✅ {}টি যাচাইয়ে অমিল নেই", CHECKS.len()) } else { format!("⚠️ {}টির মধ্যে {}টি যাচাইয়ে অমিল: {}", CHECKS.len(), bad.len(), lines(&bad)) };
    let before = {
        let db = pool.get().await.ok_or("ডাটাবেস সংযোগ পাওয়া যায়নি")?;
        first(&**db, "SELECT last_message AS m FROM cron_jobs WHERE key = 'financial_audit' AND last_status = 'success'", &[]).await.ok_or("ডাটাবেস")?
    };
    let same = before["m"].as_str().is_some_and(|m| m.split(" | ").next() == Some(head.as_str()));
    if !same {
        let (icon, title, level) = if bad.is_empty() { ("✅", "টাকার হিসাব মিলেছে", "") } else { ("🚨", "টাকার হিসাবে অমিল পাওয়া গেছে", "critical") };
        let mut fields = vec![("যাচাই".to_string(), format!("{}টি, অমিল {}টিতে", CHECKS.len(), bad.len()))];
        fields.extend(bad);
        fields.extend(sums.clone());
        fields.push(("নোট".into(), "শুধু পড়া হয়েছে, কোনো টাকা বা সারি বদলানো হয়নি।".into()));
        Event { icon, title, fields, level, ..Event::default() }.send(pool).await.ok();
    }
    Ok(format!("{head} | {}", lines(&sums)))
}
