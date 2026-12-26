//! পুরস্কার নেওয়া: চাকা, লাল খাম, সোনার ডিম, মিশন, ক্যাশব্যাক, পয়েন্ট, ব্যাজ ইত্যাদি (services/*.js-এর claim ফাংশন)।
//!
//! প্রতিটা দাবি এক ট্রানজেকশনে: টাকা যোগ, টার্নওভার, লেনদেনের সারি, নোটিফিকেশন, আর "নেওয়া হয়েছে" চিহ্ন।
//! COMMIT-এর আগে কোনো সমস্যা হলে সব ফিরে যায় ও `None` ফেরে, তখন Node অনুরোধটা প্রথম থেকে মেটায়।
//! COMMIT নিয়ে সন্দেহ থাকলে কখনো Node-এ পাঠানো হয় না, যাতে একই দাবি দুবার না চলে।
use livo_core::{js, money};
use serde_json::{json, Value};
use tokio_postgres::Transaction;

use crate::db::Noted;
use crate::rewards::{self, number, numeric, rule, rules};
use crate::texts::Texts;

#[derive(Clone, PartialEq, Debug)]
pub enum Claim {
    Wheel,
    Scratch(i32),
    Mission(i32),
    DailyTier,
    RedPacket,
    GoldenEgg,
    Cashback,
    Loyalty,
    Badge(String),
    Streak(i32),
    FreeBet(i32),
    Share,
    Weekly,
    Monthly,
    DailyLogin,
}

impl Claim {
    pub fn find(path: &str) -> Option<Claim> {
        let id = |s: &str| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.parse::<i32>().ok()).flatten().filter(|n| *n > 0 && !s.starts_with('0'));
        Some(match path {
            "/coins/daily-bonus" => Claim::DailyLogin,
            "/profile/wheel/spin" => Claim::Wheel,
            "/profile/rewards/claim" => Claim::DailyTier,
            "/profile/daily-rewards/red-packet/claim" => Claim::RedPacket,
            "/profile/daily-rewards/golden-egg/claim" => Claim::GoldenEgg,
            "/profile/cashback/claim" => Claim::Cashback,
            "/profile/loyalty/redeem" => Claim::Loyalty,
            "/profile/share/claim" => Claim::Share,
            "/profile/periodic/weekly" => Claim::Weekly,
            "/profile/periodic/monthly" => Claim::Monthly,
            _ => {
                let p = path.strip_prefix("/profile/")?;
                if let Some(s) = p.strip_prefix("vip/scratch/") {
                    Claim::Scratch(id(s)?)
                } else if let Some(s) = p.strip_prefix("missions/claim/") {
                    Claim::Mission(id(s)?)
                } else if let Some(s) = p.strip_prefix("streak/claim/") {
                    Claim::Streak(id(s)?)
                } else if let Some(s) = p.strip_prefix("freebet/claim/") {
                    Claim::FreeBet(id(s)?)
                } else {
                    let code = p.strip_prefix("badges/")?.strip_suffix("/claim")?;
                    (!code.is_empty() && code.len() <= 40 && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).then(|| Claim::Badge(code.into()))?
                }
            }
        })
    }
    pub fn feature(&self) -> Option<&'static str> {
        Some(match self {
            Claim::Wheel => "lucky_wheel",
            Claim::Scratch(_) => "vip",
            Claim::Mission(_) => "missions",
            Claim::RedPacket | Claim::GoldenEgg | Claim::DailyLogin => "daily_rewards",
            Claim::Cashback => "cashback",
            Claim::FreeBet(_) => "free_bet",
            _ => return None,
        })
    }
    /// ফর্মের পর যে পাতায় ফেরে; None = JSON উত্তর
    pub fn back(&self) -> Option<&'static str> {
        Some(match self {
            Claim::Wheel | Claim::Scratch(_) | Claim::RedPacket | Claim::GoldenEgg => return None,
            Claim::Mission(_) => "/profile/missions",
            Claim::DailyTier => "/profile/rewards",
            Claim::Cashback => "/profile/cashback",
            Claim::Loyalty => "/profile/loyalty",
            Claim::Badge(_) => "/profile/badges",
            Claim::Streak(_) => "/profile/streak",
            Claim::FreeBet(_) => "/profile/freebet",
            Claim::Share => "/profile/share",
            Claim::Weekly | Claim::Monthly => "/profile/periodic",
            Claim::DailyLogin => "/coins",
        })
    }
}

/// ফর্ম বা JSON-এর যে ঘরগুলো দাবিতে লাগে
#[derive(Default, Debug, PartialEq)]
pub struct Input {
    pub csrf: Option<String>,
    category: Option<String>,
    points: Option<String>,
    picked: Option<String>,
}
impl Input {
    /// শুধু সাধারণ বডি; অচেনা ঘর, দুবার আসা ঘর বা অন্য অক্ষর থাকলে None (Node পুরো নিয়মে দেখে, আক্রমণও ধরে)
    pub fn parse(content_type: &str, body: &[u8]) -> Option<Input> {
        let mut out = Input::default();
        if body.is_empty() {
            return Some(out);
        }
        let pairs: Vec<(String, String)> = match content_type.split(';').next()?.trim() {
            "application/x-www-form-urlencoded" => std::str::from_utf8(body).ok()?.split('&').map(|p| p.split_once('=').map(|(k, v)| (k.into(), v.into()))).collect::<Option<_>>()?,
            "application/json" => {
                // দুবার আসা ঘর serde চুপচাপ শেষেরটা রাখে, JSON.parse-ও তাই
                let v: Value = serde_json::from_slice(body).ok()?;
                v.as_object()?
                    .iter()
                    .map(|(k, v)| match v {
                        Value::String(s) => Some((k.clone(), s.clone())),
                        Value::Number(n) if n.is_u64() => Some((k.clone(), n.to_string())),
                        _ => None,
                    })
                    .collect::<Option<_>>()?
            }
            _ => return None,
        };
        for (k, v) in pairs {
            if v.len() > 200 || !v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
                return None;
            }
            let slot = match k.as_str() {
                "_csrf" => &mut out.csrf,
                "category" => &mut out.category,
                "points" => &mut out.points,
                "pickedIndex" => &mut out.picked,
                _ => return None,
            };
            if slot.replace(v).is_some() {
                return None;
            }
        }
        Some(out)
    }
}

pub enum Said {
    /// (স্ট্যাটাস, উত্তর)
    Json(u16, Value),
    /// পরের পাতায় দেখানো বার্তা (req.flash)
    Flash { ok: bool, message: String },
}
pub struct Done {
    pub said: Said,
    /// সেশনে রাখা ব্যালেন্সের কপি নতুন করতে হবে (Node যেখানে করে)
    pub coins: bool,
    /// COMMIT-এর পরে Node-এর কাজ: (কী, কোন সারি), middleware/gatewayBans.js
    pub after: Option<(&'static str, i32)>,
}
/// Ok = টাকা দেওয়া হবে, COMMIT; Err = শুধু বার্তা, কিছুই বদলাবে না
type Verdict = Option<Result<Done, Said>>;

fn flash(ok: bool, message: String) -> Said {
    Said::Flash { ok, message }
}
fn refuse(message: String) -> Verdict {
    Some(Err(flash(false, message)))
}
fn paid(message: String) -> Verdict {
    Some(Ok(Done { said: flash(true, message), coins: false, after: None }))
}

// ==================== দৈবচয়ন ====================

/// ০ থেকে n-1, সবগুলোর সমান সম্ভাবনা (CSPRNG)
pub fn below(n: u64) -> Option<u64> {
    let limit = u64::MAX - u64::MAX % n.max(1);
    loop {
        let mut b = [0u8; 8];
        getrandom::fill(&mut b).ok()?;
        let v = u64::from_le_bytes(b);
        if v < limit {
            return Some(v % n.max(1));
        }
    }
}
/// ওজন অনুযায়ী একটা; `draw` হলো ০ থেকে মোট ওজন-১
fn at_weight(weights: &[u64], mut draw: u64) -> usize {
    for (i, w) in weights.iter().enumerate() {
        if draw < *w {
            return i;
        }
        draw -= w;
    }
    weights.len() - 1
}
fn weighted(weights: &[u64]) -> Option<usize> {
    Some(at_weight(weights, below(weights.iter().sum())?))
}
fn ints(path: &str) -> Option<Vec<i64>> {
    rules().pointer(path)?.as_array()?.iter().map(Value::as_i64).collect()
}
/// চাকার ঘর: (টাকা, ওজন)
fn segments() -> Option<Vec<(i64, u64)>> {
    rules().pointer("/wheel")?.as_array()?.iter().map(|s| Some((s["prize"].as_i64()?, s["weight"].as_u64()?))).collect()
}
/// সীমায় কমে যাওয়া অঙ্কের সমান বা ঠিক নিচের ঘর, বড় পুরস্কার বাদে (wheel.js snapToSegment)
fn snap(segments: &[(i64, u64)], big: &[i64], index: usize, capped: i64) -> usize {
    if segments[index].0 == capped {
        return index;
    }
    let mut best: Option<usize> = None;
    for (i, s) in segments.iter().enumerate() {
        if !big.contains(&s.0) && s.0 <= capped && best.is_none_or(|b| s.0 > segments[b].0) {
            best = Some(i);
        }
    }
    best.unwrap_or(index)
}

// ==================== দাবি ====================

const NAMES: [(&str, &str); 11] = [
    ("first_bet", "প্রথম বাজি"),
    ("bet_50", "খেলোয়াড়"),
    ("bet_500", "অভিজ্ঞ"),
    ("first_deposit", "প্রথম ডিপোজিট"),
    ("deposit_10k", "বড় বিনিয়োগকারী"),
    ("turnover_100k", "হাই রোলার"),
    ("streak_5", "উইন স্ট্রিক"),
    ("vip_silver", "সিলভার VIP"),
    ("vip_gold", "গোল্ড VIP"),
    ("referrer", "রেফারার"),
    ("referrer_10", "টিম লিডার"),
];

pub struct Claimer<'a> {
    pub tx: &'a Transaction<'a>,
    pub user: i32,
    pub tz: &'a str,
    /// ইউজারের ভাষায়
    pub say: &'a Texts,
    /// কয়েকটা দাবির বার্তা Node সবসময় বাংলায় দেয়
    pub bangla: &'a Texts,
}

impl Claimer<'_> {
    pub async fn run(&self, claim: &Claim, input: &Input) -> Verdict {
        match claim {
            Claim::Wheel => self.wheel().await,
            Claim::Scratch(id) => self.scratch(*id).await,
            Claim::Mission(id) => self.mission(*id).await,
            Claim::DailyTier => self.daily_tier().await,
            Claim::RedPacket => self.packet(None).await,
            Claim::GoldenEgg => {
                let picked = match input.picked.as_deref() {
                    None => 0,
                    Some(p) if p.bytes().all(|b| b.is_ascii_digit()) && !p.is_empty() => p.parse::<usize>().ok().filter(|i| *i <= 7).unwrap_or(0),
                    Some(_) => return None,
                };
                self.packet(Some(picked)).await
            }
            Claim::Cashback => self.cashback(input.category.as_deref()).await,
            Claim::Loyalty => {
                let points = input.points.as_deref()?;
                (!points.is_empty() && points.len() <= 9 && points.bytes().all(|b| b.is_ascii_digit())).then_some(())?;
                self.loyalty(points.parse().ok()?).await
            }
            Claim::Badge(code) => self.badge(code).await,
            Claim::Streak(id) => self.streak(*id).await,
            Claim::FreeBet(id) => self.free_bet(*id).await,
            Claim::Share => self.share().await,
            Claim::Weekly => self.weekly().await,
            Claim::Monthly => self.monthly().await,
            Claim::DailyLogin => self.daily_login().await,
        }
    }

    // ---- সবার লাগে ----

    async fn has_deposit(&self) -> Option<bool> {
        Some(rewards::today(self.tx, self.user, self.tz).await?.has_deposit)
    }
    async fn add_coins(&self, amount: f64) -> Option<()> {
        let n = self.tx.execute("UPDATE users SET coins = coins + $1::text::numeric WHERE id = $2", &[&js::num_str(amount), &self.user]).await.noted()?;
        (n == 1).then_some(())
    }
    async fn ledger(&self, amount: f64, kind: &str, description: &str) -> Option<()> {
        self.tx
            .execute("INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1, $2::text::numeric, $3, $4)", &[&self.user, &js::num_str(amount), &kind, &description])
            .await
            .noted()
            .map(|_| ())
    }
    async fn notice(&self, title: &str, message: &str, kind: &str, category: &str) -> Option<i32> {
        self.tx
            .query_one("INSERT INTO notifications (user_id, title, message, type, category) VALUES ($1, $2, $3, $4, $5) RETURNING id", &[&self.user, &title, &message, &kind, &category])
            .await
            .noted()?
            .try_get(0)
            .noted()
    }

    /// অ্যাডমিনের বসানো সংখ্যা; না থাকলে None (services/turnover.js num)
    async fn setting(&self, key: &str) -> Option<Option<f64>> {
        setting(self.tx, key).await
    }
    /// বোনাসের টার্নওভার শর্ত (services/turnover.js createBonus)
    async fn turnover(&self, source: &str, amount: f64, multiplier: Option<f64>) -> Option<()> {
        bonus_turnover(self.tx, self.user, source, amount, multiplier).await
    }

    // ---- চাকা, খাম, ডিম ----

    /// আজকের অনুমোদিত ডিপোজিট, আর আজ সাধারণ অঙ্কে যা দেওয়া হয়েছে (depositGate.js)
    async fn cap_inputs(&self) -> Option<(f64, f64)> {
        let big: Vec<i32> = ints("/dailyReward/bigAmounts")?.into_iter().map(|n| n as i32).collect();
        let r = self
            .tx
            .query_one(
                "WITH d AS (SELECT (NOW() AT TIME ZONE $2::text)::date AS today)
                 SELECT (SELECT SUM(amount) FROM payment_requests, d WHERE user_id = $1 AND type = 'deposit' AND status = 'approved'
                          AND ((updated_at AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $2::text)::date = today)::text,
                        (SELECT SUM(prize) FROM wheel_spins, d WHERE user_id = $1 AND spin_date = today AND prize <> ALL($3::int[]))::text,
                        (SELECT SUM(amount) FROM daily_rewards, d WHERE user_id = $1 AND claim_date = today AND reward_type IN ('red_packet', 'golden_egg'))::text",
                &[&self.user, &self.tz, &big],
            )
            .await
            .noted()?;
        Some((numeric(&r, 0)?, numeric(&r, 1)? + numeric(&r, 2)?))
    }
    async fn lock_user(&self) -> Option<()> {
        self.tx.query_one("SELECT id FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted().map(|_| ())
    }

    async fn wheel(&self) -> Verdict {
        let no = |m: String| Some(Err(Said::Json(200, json!({ "success": false, "message": m }))));
        self.lock_user().await?;
        let today = rewards::today(self.tx, self.user, self.tz).await?;
        if today.spun {
            return no(self.say.get("wheel_already_spun_today"));
        }
        if !today.deposit_today {
            return no(self.say.get("wheel_locked_deposit_required"));
        }
        let (all, big) = (segments()?, ints("/dailyReward/bigAmounts")?);
        let weights = |without_big: bool| all.iter().map(|s| if without_big && big.contains(&s.0) { 0 } else { s.1 }).collect::<Vec<_>>();
        let mut index = weighted(&weights(false))?;
        if big.contains(&all[index].0) {
            let (days, list) = (rule("/dailyReward/bigCooldownDays")? as i32, big.iter().map(|n| *n as i32).collect::<Vec<_>>());
            let recent = self
                .tx
                .query_opt("SELECT 1 FROM wheel_spins WHERE user_id = $1 AND prize = ANY($2::int[]) AND spin_date > (NOW() AT TIME ZONE $3::text)::date - $4::int LIMIT 1", &[&self.user, &list, &self.tz, &days])
                .await
                .noted()?;
            if recent.is_some() {
                index = weighted(&weights(true))?;
            }
        }
        let mut prize = all[index].0;
        if prize > 0 && !big.contains(&prize) {
            let (deposited, used) = self.cap_inputs().await?;
            index = snap(&all, &big, index, money::money_cap_reward(prize as f64, deposited, used) as i64);
            prize = all[index].0; // টাকা সবসময় থামা ঘরের অঙ্ক
        }
        self.tx.execute("INSERT INTO wheel_spins (user_id, spin_date, prize) VALUES ($1, (NOW() AT TIME ZONE $2::text)::date, $3)", &[&self.user, &self.tz, &(prize as i32)]).await.noted()?;
        let notice = if prize > 0 {
            self.add_coins(prize as f64).await?;
            self.turnover("daily", prize as f64, None).await?;
            self.ledger(prize as f64, "lucky_wheel", "লাকি হুইল পুরস্কার").await?;
            self.notice("লাকি হুইল!", &format!("আপনি লাকি হুইলে {prize} টাকা জিতেছেন!"), "success", "reward").await?
        } else {
            self.notice("লাকি হুইল", "এবার কিছু পাননি। আগামীকাল আবার চেষ্টা করুন!", "info", "reward").await?
        };
        // অঙ্কটা এখানে বলা হয় না: চাকা থামার আগে ফাঁস হতো (GET /profile/wheel/result দেয়)
        Some(Ok(Done { said: Said::Json(200, json!({ "success": true, "index": index })), coins: false, after: Some(("notice", notice)) }))
    }

    /// লাল খাম; `picked` থাকলে সোনার ডিম (redpacket.js)
    async fn packet(&self, picked: Option<usize>) -> Verdict {
        let (kind, claimed_key, locked_key, note) = match picked {
            None => ("red_packet", "redpacket_already_claimed", "redpacket_locked_deposit_required", "লাল খামের দৈনিক পুরস্কার"),
            Some(_) => ("golden_egg", "goldenegg_already_claimed", "goldenegg_locked_deposit_required", "গোল্ডেন এগের দৈনিক পুরস্কার"),
        };
        let no = |key: &str| Some(Err(Said::Json(200, json!({ "ok": false, "message": self.say.get(key) }))));
        self.lock_user().await?;
        let today = rewards::today(self.tx, self.user, self.tz).await?;
        if if picked.is_some() { today.golden_egg } else { today.red_packet } {
            return no(claimed_key);
        }
        if !today.deposit_today {
            return no(locked_key);
        }
        let weights: Vec<u64> = ints("/dailyReward/weights")?.into_iter().map(|n| n as u64).collect();
        let base = ints("/dailyReward/amounts")?[weighted(&weights)?];
        let (deposited, used) = self.cap_inputs().await?;
        let amount = money::money_cap_reward(base as f64, deposited, used);
        self.tx
            .execute("INSERT INTO daily_rewards (user_id, reward_type, amount, claim_date) VALUES ($1, $2, $3::text::numeric, (NOW() AT TIME ZONE $4::text)::date)", &[&self.user, &kind, &js::num_str(amount), &self.tz])
            .await
            .noted()?;
        self.add_coins(amount).await?;
        self.ledger(amount, kind, note).await?;
        self.turnover("daily", amount, None).await?;
        let mut out = json!({ "ok": true, "amount": number(amount)? });
        if let Some(picked) = picked {
            let others = (0..8).map(|i| if i == picked { number(amount) } else { below(920).map(|n| (n + 80).into()) }).collect::<Option<Vec<Value>>>()?;
            out["reveal"] = others.into();
            out["pickedIndex"] = picked.into();
        }
        Some(Ok(Done { said: Said::Json(200, out), coins: true, after: None }))
    }

    // ---- VIP কার্ড, মিশন, দৈনিক ধাপ ----

    async fn scratch(&self, id: i32) -> Verdict {
        let card = self.tx.query_opt("SELECT to_level, level_name, amount::text, claimed_at IS NOT NULL FROM vip_scratch_cards WHERE id = $1 AND user_id = $2 FOR UPDATE", &[&id, &self.user]).await.noted()?;
        let Some(card) = card else {
            return Some(Err(Said::Json(404, json!({ "success": false, "message": self.say.get("vip_card_not_found") }))));
        };
        let amount = numeric(&card, 2)?;
        let answer = |again: bool| Some(Said::Json(200, json!({ "success": true, "amount": number(amount)?, "alreadyClaimed": again })));
        if card.try_get::<_, bool>(3).noted()? {
            return Some(Err(answer(true)?));
        }
        let level: i32 = card.try_get(0).noted()?;
        let name = card.try_get::<_, Option<String>>(1).noted()?.filter(|n| !n.is_empty()).unwrap_or_else(|| level.to_string());
        let label = format!("VIP {name} আপগ্রেড বোনাস");
        self.tx.execute("UPDATE vip_scratch_cards SET claimed_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
        self.add_coins(amount).await?;
        self.turnover("daily", amount, None).await?;
        self.ledger(amount, "vip_upgrade", &label).await?;
        self.tx
            .execute("INSERT INTO vip_reward_history (user_id, vip_level, reward_type, amount, description) VALUES ($1, $2, 'upgrade_bonus', $3::text::numeric, $4)", &[&self.user, &level, &js::num_str(amount), &label])
            .await
            .noted()?;
        Some(Ok(Done { said: answer(false)?, coins: true, after: None }))
    }

    async fn mission(&self, id: i32) -> Verdict {
        let Some(d) = self.tx.query_opt("SELECT title, reward, period::text, target_value::text, target_type::text FROM mission_defs WHERE id = $1 AND active = true", &[&id]).await.noted()? else {
            return refuse(self.say.get("missions_not_found"));
        };
        if !self.has_deposit().await? {
            return refuse(self.say.get("reward_deposit_required"));
        }
        let (title, mut reward, period): (String, i32, String) = (d.try_get(0).noted()?, d.try_get(1).noted()?, d.try_get(2).noted()?);
        let target = numeric(&d, 3)?;
        let by_count = d.try_get::<_, String>(4).noted()? == "bet_count";
        if period == "daily" {
            let row = self
                .tx
                .query_opt("SELECT id, bet_count::text, turnover::text, COALESCE(claimed_ids, '{}') FROM user_missions WHERE user_id = $1 AND mission_date = (NOW() AT TIME ZONE $2::text)::date FOR UPDATE", &[&self.user, &self.tz])
                .await
                .noted()?;
            let Some(row) = row else {
                return refuse(self.say.get("missions_no_progress_today"));
            };
            let claimed: Vec<i32> = row.try_get(3).noted()?;
            if claimed.contains(&id) {
                return refuse(self.say.get("missions_already_claimed"));
            }
            if numeric(&row, if by_count { 1 } else { 2 })? < target {
                return refuse(self.say.get("missions_not_complete"));
            }
            let earned: i64 = self.tx.query_one("SELECT COALESCE(SUM(reward), 0)::bigint FROM mission_defs WHERE period = 'daily' AND id = ANY($1::int[])", &[&claimed]).await.noted()?.try_get(0).noted()?;
            let left = rule("/dailyMissionCap")? as i64 - earned;
            if left <= 0 {
                return refuse(self.say.get("missions_daily_cap_reached"));
            }
            reward = reward.min(i32::try_from(left).ok()?);
            self.tx.execute("UPDATE user_missions SET claimed_ids = array_append(claimed_ids, $1) WHERE id = $2", &[&id, &row.try_get::<_, i32>(0).noted()?]).await.noted()?;
        } else {
            // সাপ্তাহিক: সোমবার থেকে রবিবার; বিশেষ: শুরু থেকে শেষ তারিখ। একসাথে দুটো অনুরোধ এলে UNIQUE দ্বিতীয়টা আটকায়।
            let r = self
                .tx
                .query_one(
                    "WITH n AS (SELECT date_trunc('week', NOW() AT TIME ZONE $3::text)::date AS monday),
                          p AS (SELECT CASE WHEN m.period = 'weekly' THEN monday ELSE m.start_date END AS a, CASE WHEN m.period = 'weekly' THEN monday + 6 ELSE m.end_date END AS b FROM mission_defs m, n WHERE m.id = $2)
                     SELECT p.a::text, EXISTS (SELECT 1 FROM mission_claims WHERE user_id = $1 AND mission_id = $2 AND period_key = p.a::text),
                            (SELECT SUM(bet_count) FROM user_missions WHERE user_id = $1 AND mission_date BETWEEN p.a AND p.b)::text,
                            (SELECT SUM(turnover) FROM user_missions WHERE user_id = $1 AND mission_date BETWEEN p.a AND p.b)::text FROM p",
                    &[&self.user, &id, &self.tz],
                )
                .await
                .noted()?;
            if r.try_get::<_, bool>(1).noted()? {
                return refuse(self.say.get("missions_already_claimed"));
            }
            if numeric(&r, if by_count { 2 } else { 3 })? < target {
                return refuse(self.say.get("missions_not_complete"));
            }
            self.tx.execute("INSERT INTO mission_claims (user_id, mission_id, period_key) VALUES ($1, $2, $3)", &[&self.user, &id, &r.try_get::<_, String>(0).noted()?]).await.noted()?;
        }
        self.add_coins(reward.into()).await?;
        self.turnover("daily", reward.into(), None).await?;
        self.ledger(reward.into(), "mission", &format!("মিশন: {title}")).await?;
        let notice = self.notice("মিশন সম্পন্ন!", &format!("আপনি \"{title}\" মিশন শেষ করে {reward} টাকা পেয়েছেন!"), "success", "mission").await?;
        Some(Ok(Done { said: flash(true, self.say.with("reward_coins_received", reward)), coins: false, after: Some(("notice", notice)) }))
    }

    async fn daily_tier(&self) -> Verdict {
        if !self.has_deposit().await? {
            return refuse(self.say.get("reward_deposit_required"));
        }
        let row = self
            .tx
            .query_opt("SELECT id, sports_turnover::text, COALESCE(claimed, false) FROM user_daily_rewards WHERE user_id = $1 AND reward_date = (NOW() AT TIME ZONE $2::text)::date FOR UPDATE", &[&self.user, &self.tz])
            .await
            .noted()?;
        let Some(row) = row else {
            return refuse(self.say.get("daily_reward_no_bets"));
        };
        if row.try_get::<_, bool>(2).noted()? {
            return refuse(self.say.get("daily_reward_already_claimed"));
        }
        let turnover = js::num_str(numeric(&row, 1)?);
        let Some(tier) = self.tx.query_opt("SELECT bonus_amount FROM daily_reward_tiers WHERE min_turnover <= $1::text::numeric ORDER BY min_turnover DESC LIMIT 1", &[&turnover]).await.noted()? else {
            return refuse(self.say.get("daily_reward_more_bets_needed"));
        };
        let amount: i32 = tier.try_get(0).noted()?;
        self.add_coins(amount.into()).await?;
        self.turnover("daily", amount.into(), None).await?;
        self.tx.execute("UPDATE user_daily_rewards SET claimed = true, claimed_amount = $1, claimed_at = NOW() WHERE id = $2", &[&amount, &row.try_get::<_, i32>(0).noted()?]).await.noted()?;
        self.ledger(amount.into(), "daily_reward", "দৈনিক টিয়ার রিওয়ার্ড").await?;
        self.notice("দৈনিক রিওয়ার্ড!", &format!("আপনি {amount} টাকা দৈনিক রিওয়ার্ড পেয়েছেন!"), "success", "general").await?;
        paid(self.say.with("reward_coins_received_bonus", amount))
    }

    // ---- ক্যাশব্যাক, সাপ্তাহিক, মাসিক ----

    async fn cashback(&self, category: Option<&str>) -> Verdict {
        let (key, label) = rewards::CATEGORIES.into_iter().find(|c| Some(c.0) == category).unwrap_or(rewards::CATEGORIES[0]);
        let sports = if key == "sports" { Some(rewards::sports_totals(self.tx, self.user, self.tz, 1, 1).await?) } else { None };
        if sports.is_some_and(|s| s.0 > 0.0) {
            self.tx
                .execute("INSERT INTO daily_losses (user_id, loss_date, category) VALUES ($1, (NOW() AT TIME ZONE $2::text)::date - 1, 'sports') ON CONFLICT (user_id, loss_date, category) DO NOTHING", &[&self.user, &self.tz])
                .await
                .noted()?;
        }
        let row = self
            .tx
            .query_opt(
                "SELECT id, total_bet::text, total_win::text, COALESCE(cashback_claimed, false) FROM daily_losses WHERE user_id = $1 AND loss_date = (NOW() AT TIME ZONE $2::text)::date - 1 AND category = $3 FOR UPDATE",
                &[&self.user, &self.tz, &key],
            )
            .await
            .noted()?;
        let say = self.bangla;
        let Some(row) = row else {
            return refuse(say.with("cashback_no_play_yesterday", label));
        };
        if row.try_get::<_, bool>(3).noted()? {
            return refuse(say.get("cashback_already_claimed"));
        }
        let (bet, win) = match sports {
            // সারিটা আটকানোর পরে আবার গোনা: মাঝখানে কোনো বাজি সেটেল হয়ে থাকতে পারে
            Some(_) => rewards::sports_totals(self.tx, self.user, self.tz, 1, 1).await?,
            None => (numeric(&row, 1)?, numeric(&row, 2)?),
        };
        let loss = bet - win;
        if loss <= 0.0 {
            return refuse(say.get("cashback_no_loss"));
        }
        let (amount, min) = (money::money_daily_cashback(loss), rule("/cashback/min")?);
        if amount < min {
            return refuse(say.with("cashback_min_amount", js::num_str(min)));
        }
        self.add_coins(amount).await?;
        self.turnover("daily", amount, None).await?;
        self.tx.execute("UPDATE daily_losses SET cashback_claimed = true WHERE id = $1", &[&row.try_get::<_, i32>(0).noted()?]).await.noted()?;
        self.ledger(amount, "cashback", &format!("{label} ক্যাশব্যাক")).await?;
        self.notice("ক্যাশব্যাক!", &format!("আপনি {label} থেকে {} টাকা ক্যাশব্যাক পেয়েছেন!", js::num_str(amount)), "success", "general").await?;
        paid(say.with("cashback_received", js::num_str(amount)))
    }

    async fn weekly(&self) -> Verdict {
        let say = self.bangla;
        if !self.has_deposit().await? {
            return refuse(say.get("reward_deposit_required"));
        }
        let w = rewards::weekly(self.tx, self.user, self.tz).await?;
        if w.claimed {
            return refuse(say.get("weekly_cashback_already_claimed"));
        }
        if !w.available {
            return refuse(say.with("weekly_cashback_below_min", js::num_str(rule("/weekly/min")?)));
        }
        self.periodic(w.amount, "weekly", "to_char((NOW() AT TIME ZONE $3::text)::date, 'IYYY\"-W\"IW')").await?;
        let amount = js::num_str(w.amount);
        self.ledger(w.amount, "weekly_cashback", "সাপ্তাহিক ক্যাশবক").await?;
        self.notice("সপ্তাহিক ক্যাশব্যাক!", &format!("আপনি {amount} টাকা সপ্তাহিক ক্যাশব্যাক পেয়েছেন!"), "success", "general").await?;
        paid(say.with("reward_coins_received_status_amount", amount))
    }
    async fn monthly(&self) -> Verdict {
        let say = self.bangla;
        if !self.has_deposit().await? {
            return refuse(say.get("reward_deposit_required"));
        }
        let m = rewards::monthly(self.tx, self.user, self.tz).await?;
        if m.claimed {
            return refuse(say.get("monthly_reward_already_claimed_alt"));
        }
        if !m.available {
            return refuse(say.get("monthly_reward_turnover_insufficient"));
        }
        self.periodic(m.bonus, "monthly", "to_char(date_trunc('month', NOW() AT TIME ZONE $3::text) - INTERVAL '1 month', 'YYYY-MM')").await?;
        let amount = js::num_str(m.bonus);
        self.ledger(m.bonus, "monthly_reward", "মাসিক রিওয়ার্ড").await?;
        self.notice("মাসিক রিওয়ার্!", &format!("আপনি {amount} টাকা মাসিক রিওয়ার্ড পেয়েছেন!"), "success", "general").await?;
        paid(say.with("reward_coins_received_status_bonus", amount))
    }
    /// UNIQUE(user_id, claim_type, period_key): একসাথে দুটো অনুরোধ এলে দ্বিতীয়টার সব ফিরে যায়
    async fn periodic(&self, amount: f64, kind: &str, period: &str) -> Option<()> {
        self.add_coins(amount).await?;
        self.turnover("daily", amount, None).await?;
        let sql = format!("INSERT INTO periodic_claims (user_id, claim_type, amount, period_key) VALUES ($1, $2, $4::int, {period})");
        self.tx.execute(&sql, &[&self.user, &kind, &self.tz, &(amount as i32)]).await.noted().map(|_| ())
    }

    // ---- পয়েন্ট, ব্যাজ, টানা জয়, ফ্রি বেট, শেয়ার, দৈনিক লগইন ----

    async fn loyalty(&self, points: i32) -> Verdict {
        let (say, min) = (self.bangla, rule("/loyalty/minRedeem")?);
        if f64::from(points) < min {
            return refuse(say.with("loyalty_min_redeem", js::num_str(min)));
        }
        let have = numeric(&self.tx.query_one("SELECT loyalty_points::text FROM users WHERE id = $1 FOR UPDATE", &[&self.user]).await.noted()?, 0)?;
        if have < f64::from(points) {
            return refuse(say.get("loyalty_insufficient_points"));
        }
        let coins = money::money_loyalty_coins(points.into());
        if coins <= 0.0 {
            return refuse(say.get("loyalty_amount_too_small"));
        }
        let amount = js::num_str(coins);
        self.tx.execute("UPDATE users SET loyalty_points = loyalty_points - $1::int, coins = coins + $2::text::numeric WHERE id = $3", &[&points, &amount, &self.user]).await.noted()?;
        self.turnover("daily", coins, None).await?;
        self.tx.execute("INSERT INTO loyalty_ledger (user_id, points, reason) VALUES ($1, -($2::int), 'redeem')", &[&self.user, &points]).await.noted()?;
        self.ledger(coins, "loyalty_redeem", &format!("{points} পয়েন্ট রূপান্তর")).await?;
        self.notice("পয়েন্ট রূপান্তর", &format!("{points} পয়েন্ট = {amount} টাকা যোগ হয়েছে!"), "success", "general").await?;
        paid(say.with("reward_coins_received_coins", amount))
    }

    async fn badge(&self, code: &str) -> Verdict {
        let failed = || refuse(self.say.get("rwd_claim_fail"));
        let Some((_, name)) = NAMES.into_iter().find(|n| n.0 == code) else {
            return failed();
        };
        let Some(row) = self.tx.query_opt("SELECT id, reward::text, reward_claimed_at IS NOT NULL FROM user_badges WHERE user_id = $1 AND badge_code = $2 FOR UPDATE", &[&self.user, &code]).await.noted()? else {
            return failed();
        };
        let amount = numeric(&row, 1)?;
        if row.try_get::<_, bool>(2).noted()? || amount <= 0.0 {
            return failed();
        }
        if !self.has_deposit().await? {
            return refuse(self.say.get("reward_deposit_required"));
        }
        self.tx.execute("UPDATE user_badges SET reward_claimed_at = NOW() WHERE id = $1", &[&row.try_get::<_, i32>(0).noted()?]).await.noted()?;
        self.add_coins(amount).await?;
        self.turnover("daily", amount, None).await?;
        self.ledger(amount, "badge", &format!("ব্যাজ: {name}")).await?;
        paid(self.say.get("rwd_claim_ok").replacen("{amount}", &js::num_str(amount), 1))
    }

    async fn streak(&self, id: i32) -> Verdict {
        let row = self.tx.query_opt("SELECT streak, amount::text, claimed_at IS NOT NULL FROM streak_bonuses WHERE id = $1 AND user_id = $2 FOR UPDATE", &[&id, &self.user]).await.noted()?;
        let Some(row) = row else {
            return refuse(self.say.get("rwd_claim_fail"));
        };
        if row.try_get::<_, bool>(2).noted()? {
            return refuse(self.say.get("rwd_claim_fail"));
        }
        let (streak, amount) = (row.try_get::<_, i32>(0).noted()?, numeric(&row, 1)?);
        self.tx.execute("UPDATE streak_bonuses SET claimed_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
        self.add_coins(amount).await?;
        self.turnover("daily", amount, None).await?;
        self.ledger(amount, "win_streak", &format!("{streak} টানা জয় বোনাস")).await?;
        paid(self.say.get("rwd_claim_ok").replacen("{amount}", &js::num_str(amount), 1))
    }

    async fn free_bet(&self, id: i32) -> Verdict {
        let Some(row) = self.tx.query_opt("SELECT amount, reason::text FROM free_bets WHERE id = $1 AND user_id = $2 AND status = 'active' FOR UPDATE", &[&id, &self.user]).await.noted()? else {
            return refuse(self.bangla.get("freebet_not_found_or_used"));
        };
        let amount: i32 = row.try_get(0).noted()?;
        self.add_coins(amount.into()).await?;
        if row.try_get::<_, Option<String>>(1).noted()?.as_deref() == Some("first_deposit") {
            let own = self.setting("free_bet_turnover_multiplier").await?.filter(|m| *m > 0.0).unwrap_or(5.0);
            self.turnover("free_bet", amount.into(), Some(own)).await?;
        } else {
            self.turnover("deposit", amount.into(), None).await?;
        }
        self.tx.execute("UPDATE free_bets SET status = 'used', used_at = NOW() WHERE id = $1", &[&id]).await.noted()?;
        self.ledger(amount.into(), "free_bet", "ফ্রি বেট ক্লেইম").await?;
        paid(self.bangla.with("freebet_received", amount))
    }

    async fn share(&self) -> Verdict {
        if !self.has_deposit().await? {
            return refuse(self.say.get("reward_deposit_required"));
        }
        let bonus = rule("/shareBonus")?;
        let new = self
            .tx
            .execute("INSERT INTO social_shares (user_id, share_date, bonus) VALUES ($1, (NOW() AT TIME ZONE $2::text)::date, $3) ON CONFLICT (user_id, share_date) DO NOTHING", &[&self.user, &self.tz, &(bonus as i32)])
            .await
            .noted()?;
        if new == 0 {
            return refuse(self.say.get("social_share_bonus_claimed"));
        }
        let amount = js::num_str(bonus);
        self.add_coins(bonus).await?;
        self.turnover("daily", bonus, None).await?;
        self.ledger(bonus, "social_share", "সোশ্যাল শেয়ার বোনাস").await?;
        self.notice("শেয়ার বোনাস!", &format!("শেয়ার করার জন্য {amount} টাকা পেয়েছেন!"), "success", "general").await?;
        paid(self.say.with("reward_coins_received_share", amount))
    }

    /// routes/coins.js POST /daily-bonus
    async fn daily_login(&self) -> Verdict {
        const AMOUNT: f64 = 100.0;
        if !self.has_deposit().await? {
            return refuse(self.say.get("reward_deposit_required"));
        }
        let paid_now = self
            .tx
            .execute(
                "UPDATE users SET coins = coins + 100, last_bonus_date = NOW() WHERE id = $1
                    AND (last_bonus_date IS NULL OR ((last_bonus_date AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE $2::text)::date < (NOW() AT TIME ZONE $2::text)::date)",
                &[&self.user, &self.tz],
            )
            .await
            .noted()?;
        if paid_now == 0 {
            return refuse(self.say.get("coins_daily_bonus_already_claimed"));
        }
        self.ledger(AMOUNT, "daily_bonus", "Daily login bonus").await?;
        self.turnover("daily", AMOUNT, None).await?;
        self.notice("Daily Bonus!", "You claimed 100 daily BDT", "success", "general").await?;
        Some(Ok(Done { said: flash(true, "Daily bonus claimed! +100 BDT".into()), coins: true, after: None }))
    }
}

/// অ্যাডমিনের বসানো সংখ্যা; না থাকলে None (services/turnover.js num)
async fn setting(tx: &Transaction<'_>, key: &str) -> Option<Option<f64>> {
    let row = tx.query_opt("SELECT value::text FROM site_settings WHERE key = $1", &[&key]).await.noted()?;
    Some(match row {
        Some(r) => Some(r.try_get::<_, Option<String>>(0).noted()?.map_or(0.0, |v| js::number(&v))).filter(|n| n.is_finite() && *n >= 0.0),
        None => None,
    })
}
/// বোনাসের টার্নওভার শর্ত (services/turnover.js createBonus)
pub async fn bonus_turnover(tx: &Transaction<'_>, user: i32, source: &str, amount: f64, multiplier: Option<f64>) -> Option<()> {
    let bonus = money::money_turnover_part(amount);
    if bonus <= 0.0 {
        return Some(());
    }
    let positive = |v: Option<f64>, path: &str| v.filter(|n| *n > 0.0).or_else(|| rule(path));
    let usual = positive(setting(tx, "turnover_multiplier").await?, "/turnover/multiplier")?;
    let for_deposit = positive(setting(tx, "turnover_no_bonus_multiplier").await?, "/turnover/noBonusMultiplier")?;
    let hours = setting(tx, "turnover_expiry_hours").await?.or_else(|| rule("/turnover/expiryHours"))?;
    let required = money::money_turnover_required(0.0, bonus, for_deposit, multiplier.unwrap_or(usual));
    let average = money::money_turnover_multiplier(required, bonus);
    tx
        .execute(
            "INSERT INTO deposit_turnovers (user_id, source, deposit_amount, bonus_amount, multiplier, required, status, expires_at)
             VALUES ($1, $2, 0, $3::text::numeric, $4::text::numeric, $5::text::numeric, 'active', CASE WHEN $6::float8 > 0 THEN NOW() + $6::float8 * INTERVAL '1 hour' END)",
            &[&user, &source, &js::num_str(bonus), &js::num_str(average), &js::num_str(required), &hours],
        )
        .await
        .noted()
        .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(Claim::find("/profile/missions/claim/7"), Some(Claim::Mission(7)));
        assert_eq!(Claim::find("/profile/badges/bet_50/claim"), Some(Claim::Badge("bet_50".into())));
        for bad in ["/profile/missions/claim/", "/profile/missions/claim/07", "/profile/missions/claim/+7", "/profile/missions/claim/7a", "/profile/missions/claim/99999999999", "/profile/badges/a%20b/claim", "/profile/badges//claim", "/profile/wheel/spin/", "/profile/rewards"] {
            assert_eq!(Claim::find(bad), None, "{bad}");
        }
    }

    #[test]
    fn only_plain_bodies() {
        let form = "application/x-www-form-urlencoded";
        assert_eq!(Input::parse("", b""), Some(Input::default()));
        assert_eq!(Input::parse(form, b"_csrf=abc&category=live").and_then(|i| i.category).as_deref(), Some("live"));
        assert_eq!(Input::parse("application/json; charset=utf-8", br#"{"pickedIndex":3}"#).and_then(|i| i.picked).as_deref(), Some("3"));
        for (t, b) in [(form, "category=a&category=b"), (form, "category=%27"), (form, "x=1"), (form, "category"), ("application/json", r#"{"points":-1}"#), ("application/json", r#"{"points":1.5}"#), ("application/json", r#"{"points":[1]}"#), ("application/json", "[]"), ("text/plain", "a=1"), ("multipart/form-data", "a")] {
            assert_eq!(Input::parse(t, b.as_bytes()), None, "{t} {b}");
        }
    }

    /// services/wheel.js snapToSegment-এর ফল, সব ঘর × ০–২০ টাকা
    #[test]
    fn wheel_stops_where_node_stops() {
        let (all, big) = (segments().unwrap(), ints("/dailyReward/bigAmounts").unwrap());
        let row = [0, 0, 0, 0, 0, 1, 1, 3, 3, 3, 4, 4, 4, 6, 6, 8, 8, 8, 8, 8, 10];
        for index in 0..all.len() {
            for (capped, usual) in row.into_iter().enumerate() {
                // নিজের অঙ্কই সীমা হলে নিজের ঘরে থাকে (২, ৫ ও ৯ নম্বর ঘরও ০ টাকার)
                let want = if all[index].0 == capped as i64 { index } else { usual };
                assert_eq!(snap(&all, &big, index, capped as i64), want, "ঘর {index}, সীমা {capped}");
            }
        }
    }

    #[test]
    fn weights_are_exact() {
        let w: Vec<u64> = segments().unwrap().iter().map(|s| s.1).collect();
        let total: u64 = w.iter().sum();
        let mut hits = vec![0u64; w.len()];
        for draw in 0..total {
            hits[at_weight(&w, draw)] += 1;
        }
        assert_eq!(hits, w, "প্রতিটা ঘর ঠিক তার ওজন অনুযায়ী");
        assert_eq!(at_weight(&[0, 5, 0, 5], 4), 1);
        assert_eq!(at_weight(&[0, 5, 0, 5], 5), 3);
        assert!((0..2000).all(|_| below(7).unwrap() < 7));
    }
}
