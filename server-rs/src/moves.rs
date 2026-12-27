//! গেম প্রোভাইডারের সাথে টাকা আনা-নেওয়ার হিসাব, অ্যাডমিনের জন্য: তালিকা, আটকে থাকা লেনদেনের হাতে নিষ্পত্তি, মন্দ দেনা
//! (routes/liveCasinoRoutes.js admin অংশ, routes/dbGamingAdmin.js)। প্রোভাইডারকে জিজ্ঞেস করার কাজ dock.rs ও dbg.rs দিয়ে।
use livo_core::js;
use serde_json::{json, Map, Value};

use crate::admin::{dec, int, stamps, Out, Spot};
use crate::desk::{cut, some, Deed, Desk, Done};
use crate::pages::Asked;
use crate::pg::rows;

const LIVE: &str = "/api/live-casino/admin/";
const GAMES: &str = "/api/admin/db-gaming/";
const OPEN: &str = "('pending','unknown','manual_review')";
pub const NAMES: [&str; 5] = ["live-moves", "live-debts", "live-rebates", "game-moves", "game-effects"];

pub fn seek(path: &str) -> Option<Spot> {
    let name = match (path.strip_prefix(LIVE), path.strip_prefix(GAMES)) {
        (Some("transfers"), _) => "live-moves",
        (Some("bad-debts"), _) => "live-debts",
        (Some("activity-rebates"), _) => "live-rebates",
        (_, Some("transfers")) => "game-moves",
        (_, Some("casino-effects-check")) => "game-effects",
        _ => return None,
    };
    Some(Spot { name, permission: "games_manage", id: 0, side: true })
}
pub fn find(path: &str) -> Option<Deed> {
    let deed = |name, n: &str| crate::desk::number(n).map(|id| Deed { name, permission: "games_manage", id, recent: true, side: true, ..Deed::default() });
    let of = |p: &str| -> Option<(String, String)> { p.strip_suffix("/resolve")?.split_once('/').map(|(a, b)| (a.into(), b.into())) };
    if let Some((what, n)) = path.strip_prefix(LIVE).and_then(of) {
        return match what.as_str() {
            "transfers" => deed("moves-live", &n),
            "bad-debts" => deed("moves-debt", &n),
            _ => None,
        };
    }
    let (what, n) = path.strip_prefix(GAMES).and_then(of)?;
    (what == "transfers").then(|| deed("moves-game", &n))?
}

pub fn pick(row: &Value, keys: &[&str]) -> Value {
    keys.iter().filter_map(|k| Some((k.to_string(), row.get(*k)?.clone()))).collect::<Map<_, _>>().into()
}
fn text(v: &Value) -> Option<String> {
    v.as_str().map(String::from).or_else(|| (!v.is_null()).then(|| v.to_string()))
}
pub const MOVE: [&str; 20] = [
    "id", "transfer_no", "user_id", "username", "login_name", "direction", "amount", "provider_amount", "status", "source", "local_debited", "local_credited", "provider_code", "provider_message", "check_attempts", "last_checked_at",
    "resolved_at", "resolved_by", "created_at", "updated_at",
];
const DEBT: &str = "id, user_id, login_name, transfer_no, transfer_type, round_no, payout_amount, deducted, bad_amount, bad_amount_bdt, status, note, created_at, resolved_at";
/// services/dbGaming/wallet.js publicTransfer
pub fn shown(t: &Value) -> Option<Map<String, Value>> {
    json!({ "provider": t["provider"], "transferNo": t["transfer_no"], "direction": t["direction"], "amount": js::num(dec(&t["amount"])?), "status": t["status"], "createdAt": t["created_at"], "resolvedAt": t["resolved_at"] }).as_object().cloned()
}

pub async fn load(name: &str, a: &Asked<'_>) -> Option<Out> {
    let db = a.db;
    let q = |k: &str| a.query.get(k).map_or("", String::as_str);
    Some(Out::Json(match name {
        "live-moves" => {
            let list = rows(
                db,
                "SELECT t.id, t.transfer_no, t.user_id, t.login_name, t.direction, t.amount, t.provider_amount, t.status, t.source, t.local_debited, t.local_credited, t.provider_code, t.provider_message, t.check_attempts,
                        t.last_checked_at, t.resolved_at, t.resolved_by, t.created_at, t.updated_at, u.username
                   FROM live_wallet_transfers t JOIN users u ON u.id = t.user_id WHERE ($1::text IS NULL OR t.status = $1) ORDER BY t.created_at DESC LIMIT 200",
                &[&some(q("status"))],
            )
            .await?;
            json!({ "success": true, "transfers": list.iter().map(|r| pick(r, &MOVE)).collect::<Vec<_>>() })
        }
        "live-debts" => {
            let columns = DEBT.split(", ").map(|c| format!("d.{c}")).collect::<Vec<_>>().join(", ");
            let list = rows(db, &format!("SELECT {columns}, u.username FROM live_bad_debts d LEFT JOIN users u ON u.id = d.user_id WHERE ($1 = 'all' OR d.status = $1) ORDER BY d.created_at DESC LIMIT 200"), &[&some(q("status")).unwrap_or("open")]).await?;
            json!({ "success": true, "badDebts": list })
        }
        "live-rebates" => json!({ "success": true, "rebates": rows(db, "SELECT detail_id, user_id, login_name, activity_type, activity_id, activity_name, reward_amount, created_time, received_at FROM live_activity_rebates ORDER BY received_at DESC LIMIT 200", &[]).await? }),
        "game-moves" => {
            let want: Vec<&str> = some(q("status")).unwrap_or("unknown,manual_review,pending").split(',').map(js::trim).filter(|s| !s.is_empty()).collect();
            let list = rows(db, "SELECT * FROM dbg_transfers WHERE status = ANY($1) ORDER BY created_at DESC LIMIT 200", &[&want]).await?;
            let one = |t: &Value| {
                let mut v = Map::from_iter([("id".to_string(), t["id"].clone()), ("userId".to_string(), t["user_id"].clone())]);
                v.extend(shown(t)?);
                v.extend([("providerCode".to_string(), t["provider_code"].clone()), ("providerMessage".to_string(), t["provider_message"].clone()), ("checks".to_string(), t["check_attempts"].clone())]);
                Some(Value::from(v))
            };
            json!({ "success": true, "transfers": list.iter().map(one).collect::<Option<Vec<_>>>()? })
        }
        "game-effects" => effects(a).await?,
        _ => return None,
    }))
}

/// গত ২৪ ঘণ্টার ক্যাসিনো বাজি টার্নওভার, VIP ও ক্যাশব্যাকে গোনা হয়েছে কি না
async fn effects(a: &Asked<'_>) -> Option<Value> {
    let db = a.db;
    let wallet = rows(
        db,
        "SELECT provider, COUNT(*)::int AS bets, COALESCE(SUM(amount), 0)::numeric AS amount FROM provider_transactions
          WHERE type IN ('debit','bet') AND status NOT IN ('cancelled','rolled_back') AND created_at > NOW() - INTERVAL '24 hours' GROUP BY provider",
        &[],
    )
    .await?;
    let counts = "COUNT(*)::int AS records, COUNT(*) FILTER (WHERE effects_applied_at IS NOT NULL)::int AS counted, COUNT(*) FILTER (WHERE is_settled)::int AS settled, COUNT(*) FILTER (WHERE NOT is_settled)::int AS pending, COUNT(*) FILTER (WHERE user_id IS NULL)::int AS \"noUser\"";
    let games = rows(db, &format!("SELECT provider, {counts} FROM dbg_bet_records WHERE COALESCE(bet_time, created_at) > NOW() - INTERVAL '24 hours' GROUP BY provider"), &[]).await?;
    let live = rows(db, &format!("SELECT {counts} FROM live_bet_records WHERE COALESCE(bet_time, created_at) > NOW() - INTERVAL '24 hours'"), &[]).await?;
    let scorpio = rows(
        db,
        "SELECT COUNT(*)::int AS total,
                COUNT(*) FILTER (WHERE EXISTS (SELECT 1 FROM effect_log e WHERE e.ref = 'pwe:bet:scorpio:' || pt.provider_tx_id))::int AS counted,
                COUNT(*) FILTER (WHERE u.agent_id IS NOT NULL)::int AS \"agentUsers\",
                COUNT(*) FILTER (WHERE pt.created_at > NOW() - INTERVAL '5 minutes')::int AS waiting,
                COUNT(*) FILTER (WHERE u.agent_id IS NULL AND pt.created_at <= NOW() - INTERVAL '5 minutes' AND NOT EXISTS (SELECT 1 FROM effect_log e WHERE e.ref = 'pwe:bet:scorpio:' || pt.provider_tx_id))::int AS missing
           FROM provider_transactions pt JOIN users u ON u.id = pt.user_id
          WHERE pt.provider = 'scorpio' AND pt.type = 'debit' AND pt.status NOT IN ('cancelled','rolled_back') AND pt.created_at > NOW() - INTERVAL '24 hours'",
        &[],
    )
    .await?
    .into_iter()
    .next()?;
    let mut state = rows(db, "SELECT provider AS name, last_run_at, last_status, last_message FROM dbg_sync_state", &[]).await?;
    state.extend(rows(db, "SELECT key AS name, last_run_at, last_status, last_message FROM live_sync_state", &[]).await?);
    let jobs = rows(
        db,
        "SELECT status, COUNT(*)::int AS n FROM job_queue WHERE type IN ('casino_bet_effects','provider_wallet_effects') AND payload->>'provider' = 'scorpio' AND created_at > NOW() - INTERVAL '24 hours' GROUP BY status",
        &[],
    )
    .await?;
    let none = json!({ "records": 0, "counted": 0 });
    let mut out = Vec::new();
    for w in &wallet {
        let name = w["provider"].as_str()?;
        let more = |v: &Value, k: &str| v[k].as_i64().unwrap_or(0) > 0;
        let synced = match name {
            "db_live" => live.first().cloned().unwrap_or(none.clone()),
            "db_slots" | "db_esports" | "panda_sports" => games.iter().find(|g| g["provider"] == name.replace('_', "-").as_str()).cloned().unwrap_or(none.clone()),
            "scorpio" => scorpio.clone(),
            _ => Value::Null,
        };
        let missing = more(&scorpio, "missing");
        let ok = if name == "scorpio" { !jobs.iter().any(|j| j["status"] == "failed") && !missing } else { more(&synced, "counted") };
        let reason = match (ok, name) {
            (true, _) => "ok",
            (_, "scorpio") => if missing { "not_counted" } else { "queue_failed" },
            _ if !more(&synced, "records") => "no_records",
            _ if more(&synced, "noUser") => "no_user",
            _ if synced["settled"] == 0 && more(&synced, "pending") => "not_settled",
            _ => "not_counted",
        };
        out.push(json!({ "provider": name, "walletBets24h": w["bets"], "walletAmount24h": js::num(dec(&w["amount"])?), "synced": synced, "counted": ok, "reason": reason,
            "note": if ok { "ok" } else { "বাজি আছে কিন্তু হিসাব (টার্নওভার/VIP/ক্যাশব্যাক) গোনা হয়নি — sync বা কিউ দেখুন" } }));
    }
    Some(json!({ "success": true, "providers": out, "syncState": state, "scorpioEffectJobs": jobs }))
}

impl Desk<'_> {
    pub async fn moves(&self, d: &Deed) -> Option<Done> {
        let (f, id) = (self.f, i64::from(d.id));
        let answer = |mut v: Value| {
            stamps(&mut v);
            Done::json(v)
        };
        let no = |code: u16, name: &str, why: String| self.refuse::<()>(code, json!({ "success": false, "code": name, "error": why }));
        if d.name == "moves-debt" {
            let Some(status) = f.text("status").filter(|s| matches!(*s, "recovered" | "written_off")) else { return no(400, "BAD_STATUS", "status must be recovered or written_off.".into()).and(None) };
            let note = some(f.text("note")?).map(|n| cut(n, 500)).map_or(Some(None), |n| n.map(Some))?;
            let r = self.row(&format!("UPDATE live_bad_debts SET status = $2, note = $3, resolved_at = NOW() WHERE id = $1 AND status = 'open' RETURNING {DEBT}"), &[&id, &status, &note]).await?;
            r.is_object().then_some(()).or_else(|| no(404, "NOT_FOUND", "Open bad debt not found.".into()))?;
            return Some(answer(json!({ "success": true, "badDebt": r })).only("live_casino_bad_debt_resolve", json!({ "badDebtId": id, "status": status, "note": note }).to_string()));
        }
        let live = d.name == "moves-live";
        let outcome = f.text("outcome")?;
        let good = outcome == "success";
        let known = good || outcome == "failed";
        if !live && !known {
            return no(400, "BAD_OUTCOME", "outcome must be 'success' or 'failed'.".into()).and(None);
        }
        let table = if live { "live_wallet_transfers" } else { "dbg_transfers" };
        // আগে ইউজার, তারপর লেনদেন: আগের মতো একই ক্রমে তালা
        let late = || self.refuse::<()>(409, json!({ "success": false, "error": "Transfer is already resolved" }));
        let found = self.row(&format!("SELECT user_id, status FROM {table} WHERE id = $1"), &[&id]).await?;
        if live {
            found.is_object().then_some(()).or_else(|| no(404, "NOT_FOUND", "Transfer not found.".into()))?;
            let state = found["status"].as_str()?;
            matches!(state, "pending" | "unknown" | "manual_review").then_some(()).or_else(|| no(409, "ALREADY_RESOLVED", format!("Transfer already {state}.")))?;
            known.then_some(()).or_else(|| no(400, "BAD_OUTCOME", "outcome must be success or failed".into()))?;
        }
        found.is_object().then_some(()).or_else(late)?;
        let user = int(&found["user_id"])? as i32;
        self.row("SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&user]).await?.is_object().then_some(())?;
        let t = self.row(&format!("SELECT * FROM {table} WHERE id = $1 AND status IN {OPEN} FOR UPDATE"), &[&id]).await?;
        t.is_object().then_some(()).or_else(late)?;
        let (no, amount) = (t["transfer_no"].as_str()?, text(&t["amount"])?);
        let owner = if live { "Live casino" } else { t["provider"].as_str()? };
        let (out, credited) = (t["direction"] == "out", t["local_credited"] == true);
        let mut status = if good { "success" } else { "failed" };
        // প্রোভাইডার থেকে বেরিয়েছে অথচ এখানে জমা হয়নি, বা এখান থেকে কেটেছে অথচ ওখানে পৌঁছায়নি
        let pay = if good && out && !credited {
            Some((if live { "live_casino_transfer_out" } else { "dbg_transfer_out" }, format!("{owner} → main wallet ({no})")))
        } else if !good && t["direction"] == "in" && t["local_debited"] == true && !credited {
            status = "refunded";
            Some((if live { "live_casino_refund" } else { "dbg_refund" }, format!("{owner} deposit not executed — refunded ({no})")))
        } else {
            None
        };
        if let Some((kind, why)) = pay {
            (self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&amount, &user]).await? == 1).then_some(())?;
            self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&user, &amount, &kind, &why]).await?;
        }
        let by = format!("admin:{}", self.me);
        let message = (!good).then_some(if live { "resolved manually by admin" } else { "resolved by admin" });
        let r = self
            .row(
                &format!("UPDATE {table} SET status = $2::varchar, local_credited = local_credited OR ($2::varchar = 'refunded') OR ($2::varchar = 'success' AND direction = 'out'), provider_message = COALESCE($4, provider_message), resolved_at = NOW(), resolved_by = $3, updated_at = NOW() WHERE id = $1 RETURNING *"),
                &[&id, &status, &by, &message],
            )
            .await?;
        r.is_object().then_some(())?;
        Some(if live {
            answer(json!({ "success": true, "transfer": pick(&r, &MOVE) })).only("live_casino_transfer_resolve", json!({ "transferId": id, "outcome": if good { "success" } else { "failed" } }).to_string())
        } else {
            answer(json!({ "success": true, "transfer": shown(&r)? })).far("dbg_transfer_resolve", json!({ "transferId": r["id"], "provider": r["provider"], "transferNo": no, "status": status }).to_string())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(find("/api/live-casino/admin/transfers/7/resolve").map(|d| (d.name, d.id, d.recent)), Some(("moves-live", 7, true)));
        assert_eq!(find("/api/admin/db-gaming/transfers/7/resolve").map(|d| d.name), Some("moves-game"));
        for p in ["/api/admin/db-gaming/transfers/7/check", "/api/admin/db-gaming/bad-debts/7/resolve", "/api/live-casino/admin/transfers/7x/resolve", "/api/live-casino/transfers"] {
            assert!(find(p).is_none() && seek(p).is_none(), "{p}");
        }
    }
}
