//! বাজির ফল মেটানো: অ্যাডমিন বিজয়ী বাছলে একটা মার্কেটের সব বাজি ও অ্যাকুমুলেটরের লেগ, এক ট্রানজেকশনে
//! (routes/admin.js POST /markets/:id/settle, services/settlement.js, accumulator.js, turnover.js addTurnover)।
//!
//! None = কিছুই হয়নি, কারণটা turned.rs জানায়। একই বাজি দুবার মেটে না: মার্কেটের সারি লক, status = 'pending' আর খাতার অনন্য (ref_bet_id, type)।
use hyper::header;
use hyper::http::request::Parts;
use hyper::Response;
use livo_core::{js, money};
use serde_json::{json, Value};
use std::net::IpAddr;
use tokio_postgres::Transaction;

use crate::accounts::Tally;
use crate::db::Noted;
use crate::limits::{Who, ADMIN, USER};
use crate::pg::rows;
use crate::reads::{agent_of, broken, Reads, Reply};
use crate::rewards::rule;
use crate::session::{is_english, Admin};
use crate::Body;

/// "/admin/markets/12/settle" → 12
pub fn find(path: &str) -> Option<i32> {
    let id = path.strip_prefix("/admin/markets/")?.strip_suffix("/settle")?;
    id.parse::<i32>().ok().filter(|n| *n > 0 && n.to_string() == id)
}

fn n(v: &Value) -> Option<f64> {
    match v {
        Value::Null => Some(0.0),
        Value::Number(x) => x.as_f64(),
        Value::String(s) => s.parse().ok(),
        _ => None,
    }
}

/// Lay বাজির দায়; লেখা না থাকলে (পুরনো সারি) হিসাব করে (services/layBet.js)
fn risk(b: &Value) -> Option<f64> {
    if b["bet_type"] == "lay" && b["liability"].is_null() {
        return Some(money::money_lay_liability(n(&b["stake"])?, n(&b["odd"])?));
    }
    n(&b["liability"])
}

pub struct Book<'a> {
    tx: &'a Transaction<'a>,
    /// এর নিচের অডসে টার্নওভার গোনা হয় না
    min_odds: f64,
    /// (বিজ্ঞপ্তির id, ইউজার)
    pub notices: Vec<(i32, i32)>,
}
impl<'a> Book<'a> {
    pub async fn open(tx: &'a Transaction<'a>) -> Option<Book<'a>> {
        let min = tx.query_opt("SELECT value::text FROM site_settings WHERE key = 'turnover_min_odds' AND value IS NOT NULL", &[]).await.noted()?;
        let min = match min {
            Some(r) => Some(js::number(&r.try_get::<_, String>(0).noted()?)).filter(|v| v.is_finite() && *v >= 0.0),
            None => None,
        };
        Some(Book { tx, min_odds: min.or_else(|| rule("/turnover/minOdds"))?, notices: Vec::new() })
    }
    async fn run(&self, sql: &str, args: &[&(dyn tokio_postgres::types::ToSql + Sync)]) -> Option<u64> {
        self.tx.execute(sql, args).await.noted()
    }
    async fn tell(&mut self, user: i32, title: &str, message: &str, kind: &str) -> Option<()> {
        let id = self.tx.query_one("INSERT INTO notifications (user_id, title, message, type) VALUES ($1,$2,$3,$4) RETURNING id", &[&user, &title, &message, &kind]).await.noted()?.try_get(0).noted()?;
        self.notices.push((id, user));
        Some(())
    }

    /// services/turnover.js addTurnover; `placed` = বাজি বসানোর সময়: তার পরের ডিপোজিটে গোনা হয় না
    async fn turnover(&self, user: i32, reference: &str, stake: f64, odds: f64, placed: i64) -> Option<()> {
        if stake <= 0.0 || (self.min_odds > 0.0 && odds < self.min_odds) {
            return Some(());
        }
        let agents: bool = self.tx.query_one("SELECT agent_id IS NOT NULL FROM users WHERE id = $1", &[&user]).await.noted()?.try_get(0).noted()?;
        if agents {
            return Some(());
        }
        let new = self.run("INSERT INTO turnover_events (user_id, ref, category, amount) VALUES ($1,$2,'sports',$3::text::numeric) ON CONFLICT (user_id, ref) DO NOTHING", &[&user, &reference, &js::num_str(stake)]).await?;
        if new == 0 {
            return Some(());
        }
        // মেয়াদ শেষ হওয়াগুলোর বোনাস আগে কাটে
        crate::cron::expire_in(self.tx, user).await.noted()?;
        let open = self
            .tx
            .query(
                "SELECT id, ROUND(required - sports_done - casino_done, 2)::text, FLOOR(EXTRACT(EPOCH FROM created_at) * 1000)::bigint
                   FROM deposit_turnovers WHERE user_id = $1 AND status = 'active' ORDER BY created_at ASC, id ASC FOR UPDATE",
                &[&user],
            )
            .await
            .noted()?;
        let mut left = stake;
        for t in &open {
            if left <= 0.0 || t.try_get::<_, i64>(2).noted()? > placed {
                continue;
            }
            let (id, need): (i32, f64) = (t.try_get(0).noted()?, t.try_get::<_, String>(1).noted()?.parse().ok()?);
            if need <= 0.0 {
                self.run("UPDATE deposit_turnovers SET status='completed', completed_at=NOW(), updated_at=NOW() WHERE id=$1 AND status='active'", &[&id]).await?;
                continue;
            }
            let part = left.min(need);
            self.run(
                "UPDATE deposit_turnovers SET sports_done = sports_done + $1::text::numeric, updated_at = NOW(),
                        status = CASE WHEN sports_done + casino_done + $1::text::numeric >= required THEN 'completed' ELSE status END,
                        completed_at = CASE WHEN sports_done + casino_done + $1::text::numeric >= required THEN NOW() ELSE completed_at END
                  WHERE id = $2 AND status = 'active'",
                &[&js::num_str(part), &id],
            )
            .await?;
            left = money::money_round2(left - part);
        }
        Some(())
    }

    /// Back জিতলে stake × odd, Lay জিতলে stake + liability; হারলে শুধু খাতায় ০ টাকার সারি। ফেরত: জিতেছে কি না
    async fn single(&mut self, b: &Value, winner: &str) -> Option<bool> {
        let won = (b["runner"].as_str().unwrap_or("null") == winner) != (b["bet_type"] == "lay");
        self.close(b, won).await
    }
    pub async fn close(&mut self, b: &Value, won: bool) -> Option<bool> {
        let (id, user) = (i32::try_from(b["id"].as_i64()?).ok()?, i32::try_from(b["user_id"].as_i64()?).ok()?);
        let lay = b["bet_type"] == "lay";
        (self.run("UPDATE bets SET status = $1, settled_at = NOW() WHERE id = $2 AND status = 'pending'", &[&if won { "won" } else { "lost" }, &id]).await? == 1).then_some(())?;
        let (stake, odd, liability) = (n(&b["stake"])?, n(&b["odd"])?, risk(b)?);
        let credit = match (won, lay) {
            (false, _) => 0.0,
            (true, true) => stake + liability,
            (true, false) => money::money_back_payout(stake, odd),
        };
        let (s, l, c) = (js::num_str(stake), js::num_str(liability), js::num_str(credit));
        let (kind, note) = match (lay, won) {
            (true, true) => ("lay_win", format!("Lay won — stake {s} + liability {l} returned")),
            (true, false) => ("lay_loss", format!("Lay lost — liability {l} retained by house")),
            (false, true) => ("bet_win", format!("Bet won — payout {c}")),
            (false, false) => ("bet_loss", format!("Bet lost — stake {s}")),
        };
        self.pay(b, id, user, credit, kind, &note).await?;
        let demo = b["is_demo"] == true;
        self.turnover(user, &format!("bet:{id}"), if demo { 0.0 } else if lay { liability } else { stake }, odd, b["placed"].as_i64()?).await?;
        match (won, lay) {
            (true, _) => self.tell(user, if lay { "Lay বেট জয়!" } else { "বেট জয়!" }, &format!("আপনি {c} টাকা জিতেছেন!"), "success").await?,
            (false, true) => self.tell(user, "বেট ফলাফল", &format!("আপনার লে বেটটি হেরে গেছে — {l} টাকা লায়াবিলিটি হারিয়েছেন।"), "error").await?,
            (false, false) => self.tell(user, "বেট ফলাফল", "আপনার বেটটি হেরে গেছে।", "error").await?,
        }
        Some(won)
    }

    /// টাকা দেওয়া ও খাতায় লেখা; ডেমো বাজির ব্যালেন্স ও খাতা আলাদা
    async fn pay(&self, b: &Value, id: i32, user: i32, credit: f64, kind: &str, note: &str) -> Option<()> {
        let text = js::num_str(credit);
        let demo = b["is_demo"] == true;
        if credit > 0.0 {
            let sql = if demo { "UPDATE users SET demo_balance = COALESCE(demo_balance,0) + $1::text::numeric WHERE id = $2" } else { "UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2" };
            self.run(sql, &[&text, &user]).await?;
        }
        if demo {
            self.run("INSERT INTO demo_transactions (user_id, category, type, amount, description) VALUES ($1,'sports',$2,$3::text::numeric,$4)", &[&user, &kind, &text, &format!("{note} (demo)")]).await?;
        } else {
            self.run("INSERT INTO coin_transactions (user_id, amount, type, description, ref_bet_id) VALUES ($1,$2::text::numeric,$3,$4,$5)", &[&user, &text, &kind, &note, &id]).await?;
        }
        Some(())
    }

    /// সব লেগের ফল এলে একটা অ্যাকুমুলেটর মেটে; বাতিল লেগ থাকলে দাম নতুন করে (accumulator.js resolveAcca)
    async fn acca(&mut self, id: i32) -> Option<f64> {
        let Some(a) = rows(self.tx, "SELECT user_id, stake, total_odd, potential_win, FLOOR(EXTRACT(EPOCH FROM created_at AT TIME ZONE current_setting('TimeZone')) * 1000)::float8 AS placed FROM accumulators WHERE id = $1 AND status = 'pending' FOR UPDATE", &[&id]).await?.pop() else {
            return Some(0.0);
        };
        let legs = rows(self.tx, "SELECT status, odd FROM accumulator_selections WHERE acca_id = $1", &[&id]).await?;
        let live: Vec<&Value> = legs.iter().filter(|l| l["status"] != "void").collect();
        let user = i32::try_from(a["user_id"].as_i64()?).ok()?;
        let stake = n(&a["stake"])?;
        if live.is_empty() {
            // সব লেগ বাতিল: স্টেক ফেরত
            let text = js::num_str(stake);
            self.run("UPDATE accumulators SET status = 'void', settled_at = NOW() WHERE id = $1", &[&id]).await?;
            self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&text, &user]).await?;
            self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2::text::numeric,'accumulator_void','অ্যাকুমুলেটর বাতিল — স্টেক ফেরত')", &[&user, &text]).await?;
            self.later("acca_bet_reversal", json!({ "accaId": id })).await?;
            self.tell(user, "অ্যাকুমুলেটর বাতিল", &format!("আপনার অ্যাকুমুলেটর বাতিল হয়েছে — {text} টাকা ফেরত দেওয়া হয়েছে।"), "info").await?;
            return Some(stake);
        }
        let (mut odd, mut win) = (n(&a["total_odd"])?, a["potential_win"].as_str()?.to_string());
        if live.len() < legs.len() {
            let price = money::acca_price(&json!({ "stake": stake, "odds": live.iter().map(|l| n(&l["odd"])).collect::<Option<Vec<_>>>()? }));
            let [total, boost, new] = ["totalOdd", "boost", "potentialWin"].map(|k| price[k].as_f64());
            (odd, win) = (total?, js::num_str(new?));
            self.run("UPDATE accumulators SET total_odd = $2::text::numeric, boost_percent = $3::text::numeric, potential_win = $4::text::numeric WHERE id = $1", &[&id, &js::num_str(odd), &js::num_str(boost?), &win]).await?;
        }
        let lost = live.iter().any(|l| l["status"] == "lost");
        if !lost && live.iter().any(|l| l["status"] == "pending") {
            return Some(0.0);
        }
        self.run("UPDATE accumulators SET status = $2, settled_at = NOW() WHERE id = $1", &[&id, &if lost { "lost" } else { "won" }]).await?;
        self.turnover(user, &format!("acca:{id}"), stake, odd, a["placed"].as_f64()? as i64).await?;
        if lost {
            return self.tell(user, "অ্যাকুমুলেটর", "দুঃখিত, আপনার অ্যাকুমুলেটর বাজিটি হেরে গেছে।", "error").await.map(|()| 0.0);
        }
        self.run("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&win, &user]).await?;
        self.run("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2::text::numeric,'accumulator_win','অ্যাকুমুলেটর জয়')", &[&user, &win]).await?;
        self.tell(user, "অ্যাকুমুলেটর জয়!", &format!("অভিনন্দন! আপনি অ্যাকুমুলেটরে {win} টাকা জিতেছেন!"), "success").await.map(|()| 0.0)
    }

    /// এক বাজির সারি, মেটানোর জন্য লক করা; id দিলে শুধু সেটা, নইলে মার্কেটের সব অপেক্ষমাণ
    pub async fn bets(&self, market: Option<i32>, id: Option<i32>) -> Option<Vec<Value>> {
        let mut list = rows(self.tx, "SELECT id, user_id, runner, odd, stake, liability, bet_type, is_demo, status, FLOOR(EXTRACT(EPOCH FROM created_at AT TIME ZONE current_setting('TimeZone')) * 1000)::float8 AS placed FROM bets WHERE (market_id = $1 OR id = $2) AND status = 'pending' ORDER BY id FOR UPDATE", &[&market, &id]).await?;
        for b in &mut list {
            b["placed"] = (b["placed"].as_f64()? as i64).into();
        }
        Some(list)
    }
    async fn later(&self, kind: &str, what: Value) -> Option<()> {
        let tries = std::env::var("QUEUE_MAX_ATTEMPTS").ok().and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(3);
        self.run("INSERT INTO job_queue (type, payload, max_attempts, available_at) VALUES ($1, $2, $3, NOW() + INTERVAL '30 seconds')", &[&kind, &what, &tries]).await.map(|_| ())
    }

    /// মার্কেট বাতিল: সব অপেক্ষমাণ বাজির ঝুঁকির টাকা ফেরত, অ্যাকুমুলেটরে শুধু এই লেগটা বাদ (routes/admin.js voidMarketTx)।
    /// ফেরত: (কতগুলো, কত টাকা); মেটা মার্কেটে Some(None)
    pub async fn void(&mut self, market: i32, why: &str) -> Option<Option<(usize, f64)>> {
        let m = rows(self.tx, "SELECT status FROM markets WHERE id = $1 FOR UPDATE", &[&market]).await?.pop();
        // নেই বা মেটানো হয়ে গেছে
        let Some(_) = m.filter(|m| m["status"] != "settled") else { return Some(None) };
        let bets = self.bets(Some(market), None).await?;
        let (mut count, mut total) = (bets.len(), 0.0);
        for b in &bets {
            let (id, user) = (i32::try_from(b["id"].as_i64()?).ok()?, i32::try_from(b["user_id"].as_i64()?).ok()?);
            let lay = b["bet_type"] == "lay";
            let refund = if lay { risk(b)? } else { n(&b["stake"])? };
            let text = js::num_str(refund);
            (self.run("UPDATE bets SET status = 'void', settled_at = NOW() WHERE id = $1 AND status = 'pending'", &[&id]).await? == 1).then_some(())?;
            self.pay(b, id, user, refund, if lay { "lay_void" } else { "bet_void" }, &format!("Bet void — {why} — {text} refunded")).await?;
            if b["is_demo"] != true {
                self.later("sports_bet_reversal", json!({ "betId": id })).await?;
            }
            self.tell(user, "বেট বাতিল", &format!("আপনার বেটটি বাতিল হয়েছে — {text} টাকা ফেরত দেওয়া হয়েছে।"), "info").await?;
            total += refund;
        }
        let back: Vec<f64> = self.legs(market, None).await?.into_iter().filter(|r| *r > 0.0).collect();
        count += back.len();
        total += back.iter().fold(0.0, |a: f64, b| a + b);
        self.run("UPDATE markets SET status = 'void', updated_at = NOW() WHERE id = $1", &[&market]).await?;
        Some(Some((count, total)))
    }
    /// অ্যাকুমুলেটরের এই মার্কেটের লেগগুলো; winner না থাকলে বাতিল। ফেরত: প্রতি স্লিপে ফেরত যাওয়া টাকা
    async fn legs(&mut self, market: i32, winner: Option<&str>) -> Option<Vec<f64>> {
        let legs = rows(self.tx, "SELECT id, acca_id, runner FROM accumulator_selections WHERE market_id = $1 AND status = 'pending' ORDER BY acca_id, id FOR UPDATE", &[&market]).await?;
        let mut slips: Vec<i32> = Vec::new();
        for l in &legs {
            let (leg, slip) = (i32::try_from(l["id"].as_i64()?).ok()?, i32::try_from(l["acca_id"].as_i64()?).ok()?);
            let status = winner.map_or("void", |w| if l["runner"].as_str().unwrap_or("null") == w { "won" } else { "lost" });
            self.run("UPDATE accumulator_selections SET status = $1 WHERE id = $2", &[&status, &leg]).await?;
            if slips.last() != Some(&slip) {
                slips.push(slip);
            }
        }
        let mut out = Vec::new();
        for s in slips {
            out.push(self.acca(s).await?);
        }
        Some(out)
    }

    /// ফেরত: (কতগুলো বাজি, কতজন জিতেছে)
    async fn market(&mut self, id: i32, winner: &str) -> Option<Result<(usize, usize), &'static str>> {
        let Some(m) = rows(self.tx, "SELECT status, odds, depth FROM markets WHERE id = $1 FOR UPDATE", &[&id]).await?.pop() else { return Some(Err("admin_market_not_found")) };
        if m["status"] == "settled" || m["status"] == "void" {
            return Some(Err("admin_market_already_settled"));
        }
        // ভুল নাম দিলে সব বাজি ভুলভাবে মিটত, তাই মার্কেটের রানার হতেই হবে
        let names = |v: &Value| match v {
            Value::Object(o) => o.keys().cloned().collect(),
            Value::Array(a) => (0..a.len()).map(|i| i.to_string()).collect(),
            _ => Vec::new(),
        };
        let known: Vec<String> = [&m["odds"], &m["depth"]].into_iter().flat_map(names).collect();
        if !known.is_empty() && !known.iter().any(|k| k == winner) {
            return Some(Err("admin_select_winner"));
        }
        let bets = self.bets(Some(id), None).await?;
        let mut winners = 0;
        for b in &bets {
            winners += usize::from(self.single(b, winner).await?);
        }
        self.run("UPDATE markets SET status = 'settled', updated_at = NOW() WHERE id = $1", &[&id]).await?;
        self.legs(id, Some(winner)).await?;
        Some(Ok((bets.len(), winners)))
    }
}

impl Reads {
    /// লগইন করা অ্যাডমিন, এখনো অ্যাডমিন, ব্যান নয়, আর এই অনুমতি আছে (middleware/auth.js isAdmin, services/rbac.js); সব প্রতিবার ডাটাবেস থেকে
    pub async fn staff(&self, h: &header::HeaderMap, db: &tokio_postgres::Client, permission: &str) -> Option<Admin> {
        let admin = self.sessions.load_admin(h, db).await?;
        let row = db
            .query_opt(
                "SELECT r.key = 'super_admin' OR COALESCE((r.permissions::jsonb->$2) = 'true'::jsonb, false) FROM users u JOIN roles r ON r.key = u.role_key
                  WHERE u.id = $1 AND u.role = 'admin' AND NOT COALESCE(u.is_banned, false) AND u.deleted_at IS NULL AND NOT COALESCE(u.must_reset_password, false)",
                &[&admin.session.user.as_ref()?.id, &permission],
            )
            .await
            .noted()??;
        row.try_get::<_, bool>(0).noted()?.then_some(())?;
        crate::db::of_staff(db).await?;
        Some(admin)
    }

    /// দ্বিতীয় মান: after.rs-এর কাজ (সকেটে জানানো, খাতায় লেখা)
    pub async fn settle(&self, market: i32, req: &Parts, body: &[u8], ip: IpAddr) -> Option<(Response<Body>, Value)> {
        let h = &req.headers;
        let text = |n: &str| h.get(n).map_or(Some(""), |v| v.to_str().ok());
        let origin = self.same_origin(h)?;
        let f = crate::desk::Fields::read(text("content-type")?, body)?;
        let winner = f.text("winning_runner").unwrap_or("");
        let mut db = self.db.get().await?;
        let admin = self.staff(h, &db, "matches_manage").await?;
        let user = admin.session.user.as_ref()?;
        let given = f.text("_csrf").filter(|t| !t.is_empty()).unwrap_or(text("x-csrf-token")?);
        (self.sessions.csrf_ok(&admin.session, given) && admin.confirmed).then_some(())?;
        let texts = self.texts.get(is_english(Some(&admin.session), h))?;
        let to = crate::turned::came_from(text("referer")?, text("host")?, "/admin");
        self.general.hit(Who::User(user.id), &USER)?;
        let tally = Tally::add(&db, vec![crate::accounts::ip_key(ip)?.replacen("ip:", "rl:adminaction:", 1)]).await?;
        let used = *tally.hits.first()?;
        if used.0 > ADMIN.max as i32 && !crate::owner::is(&db, user.id).await? {
            tally.undo(&db).await;
            // সীমার উত্তর turned.rs-এ
            return None;
        }
        let quota = (&ADMIN, (ADMIN.max.saturating_sub(used.0 as u32), used.1));

        let work = async {
            if winner.is_empty() {
                return Some(Err("admin_select_winner"));
            }
            let tx = db.transaction().await.noted()?;
            let mut book = Book::open(&tx).await?;
            let (bets, winners) = match book.market(market, winner).await? {
                Ok(done) => done,
                Err(why) => return Some(Err(why)),
            };
            let notices: Vec<i32> = std::mem::take(&mut book.notices).into_iter().map(|n| n.0).collect();
            Some(Ok((bets, winners, notices, tx.commit().await.noted().is_some())))
        };
        let encoding = crate::assets::accepted(h).unwrap_or(None);
        let reply = Reply { origin, ..Reply::found(to, h.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("")) };
        let (bets, winners, notices, sure) = match work.await.unwrap_or(Err("admin_settle_failed")) {
            Ok(done) => done,
            Err(why) => {
                self.sessions.remember_admin(&admin, Some(("error", &texts.get(why))), &db).await;
                return Some((self.reply(h, reply, encoding, Some(&admin.session), quota)?, Value::Null));
            }
        };

        // এখান থেকে None ফেরানো যাবে না। COMMIT-এর ফল জানা না গেলে শুধু সমস্যা জানানো হয়, আবার চেষ্টা নয়।
        let message = if sure { texts.get("admin_settle_done").replacen("{value1}", &bets.to_string(), 1).replacen("{value2}", &winners.to_string(), 1) } else { texts.get("admin_settle_failed") };
        self.sessions.remember_admin(&admin, Some((if sure { "success" } else { "error" }, &message)), &db).await;
        let what = json!({
            "kind": "settled", "sure": sure, "market": market, "winner": winner, "bets": bets, "winners": winners, "notices": notices, "admin": user.id, "username": user.raw["username"],
            "ip": ip.to_string(), "ua": agent_of(h)
        });
        Some((self.reply(h, reply, encoding, Some(&admin.session), quota).unwrap_or_else(broken), what))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!((find("/admin/markets/12/settle"), find("/admin/markets/012/settle"), find("/admin/markets/0/settle"), find("/admin/markets/1/odds")), (Some(12), None, None, None));
    }
}
