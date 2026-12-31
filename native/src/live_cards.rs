//! লাইভ ক্যাসিনোর cardInfo পড়া (utils/liveCardParser.js-এর হিসাব)।
//!
//! প্রোভাইডারের ভুল ডেটায় আগের কোড কী ফেরত দিত তা-ও রাখা হয়েছে: অচেনা কার্ডের rank নেই (None), আর হিসাবে
//! সেটা NaN, যা JSON-এ null হয়।
use crate::js::{self, num, num_str, sort_v8, to_int};
use regex_lite::Regex;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("../data/live_cards.json")).expect("live_cards.json"))
}
pub fn constants(_: &Value) -> Value {
    data().clone()
}

// ==================== কার্ড ====================
// rank = code / 4 + 1 (1=A … 13=K), suit = code % 4 (0=♦ 1=♣ 2=♥ 3=♠)

const RANKS: [&str; 14] = ["", "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];
const SUITS: [(&str, &str, &str, &str); 4] =
    [("diamonds", "♦", "方块", "red"), ("clubs", "♣", "梅花", "black"), ("hearts", "♥", "红桃", "red"), ("spades", "♠", "黑桃", "black")];

#[derive(Clone, Copy)]
struct Card {
    code: f64,
    rank: Option<u8>,
    suit: Option<u8>,
}

impl Card {
    fn from_code(code: f64) -> Card {
        if (0.0..=51.0).contains(&code) {
            let n = code as u8;
            Card { code, rank: Some(n / 4 + 1), suit: Some(n % 4) }
        } else {
            Card { code, rank: None, suit: None }
        }
    }
    fn parse(s: Option<&str>) -> Card {
        Card::from_code(s.map_or(f64::NAN, to_int))
    }
    fn rank_label(&self) -> &'static str {
        self.rank.map_or("undefined", |r| RANKS[r as usize])
    }
    fn label(&self) -> String {
        match (self.rank, self.suit) {
            (Some(r), Some(s)) => format!("{}{}", RANKS[r as usize], SUITS[s as usize].1),
            _ => "?".into(),
        }
    }
    /// A = ১৪ (পোকার)
    fn high(&self) -> Option<u8> {
        self.rank.map(|r| if r == 1 { 14 } else { r })
    }
    /// ব্যাকারাট: ১০, J, Q, K = ০
    fn baccarat(&self) -> f64 {
        self.rank.map_or(f64::NAN, |r| if r >= 10 { 0.0 } else { f64::from(r) })
    }
    /// ১০-এর বেশি হলে ১০
    fn ten(&self) -> f64 {
        self.rank.map_or(f64::NAN, |r| f64::from(r.min(10)))
    }
    fn json(&self) -> Value {
        match (self.rank, self.suit) {
            (Some(r), Some(s)) => {
                let (key, symbol, zh, color) = SUITS[s as usize];
                json!({ "code": num(self.code), "valid": true, "rank": r, "rankLabel": RANKS[r as usize],
                    "suit": key, "suitSymbol": symbol, "suitZh": zh, "color": color, "label": self.label() })
            }
            _ => json!({ "code": num(self.code), "valid": false, "label": "?" }),
        }
    }
}

fn split(raw: &str) -> Vec<&str> {
    raw.split(';').map(js::trim).collect()
}
fn ints(seg: Option<&str>) -> Vec<f64> {
    seg.unwrap_or("").split(':').map(to_int).filter(|n| n.is_finite()).collect()
}
fn cards(seg: Option<&&str>) -> Vec<Card> {
    // তালিকার সংখ্যা JS-এ আবার লেখা হয়ে পড়া হতো; 1e21 বা বেশি হলে "1e+21" হয়ে বাতিল হতো
    ints(seg.copied()).into_iter().map(|n| Card::from_code(if n.abs() >= 1e21 { f64::NAN } else { n })).collect()
}
fn list(c: &[Card]) -> Value {
    c.iter().map(Card::json).collect()
}
fn max_code(c: &[Card]) -> f64 {
    c.iter().fold(f64::NEG_INFINITY, |m, x| if x.code.is_nan() || m.is_nan() { f64::NAN } else { m.max(x.code) })
}
fn at(v: &[Option<u8>], i: usize) -> Option<u8> {
    v.get(i).copied().flatten()
}
fn opt(v: Option<u8>) -> f64 {
    v.map_or(f64::NAN, f64::from)
}
fn pick<'a>(cmp: f64, a: &'a str, b: &'a str, tie: &'a str) -> &'a str {
    if cmp > 0.0 {
        a
    } else if cmp < 0.0 {
        b
    } else {
        tie
    }
}
fn odd_even(n: f64) -> &'static str {
    if n % 2.0 != 0.0 { "odd" } else { "even" }
}
/// বেস অবজেক্টে বাড়তি ঘর যোগ
fn merge(mut base: Value, extra: Value) -> Value {
    if let (Some(b), Value::Object(e)) = (base.as_object_mut(), extra) {
        b.extend(e);
    }
    base
}

// ==================== হাতের মূল্যায়ন ====================

fn baccarat_points(c: &[Card]) -> f64 {
    c.iter().map(Card::baccarat).fold(0.0, |a: f64, b| a + b) % 10.0
}

struct Bull {
    niu: f64,
    label: String,
    max: f64,
}
impl Bull {
    fn json(&self) -> Value {
        json!({ "niu": num(self.niu), "label": self.label, "maxCard": num(self.max) })
    }
    fn cmp(&self, o: &Bull) -> f64 {
        if self.niu != o.niu { self.niu - o.niu } else { self.max - o.max }
    }
}
/// তিন কার্ডের যোগফল ১০-এর গুণিতক হলে "bull"
fn evaluate_bull(c: &[Card]) -> Bull {
    let max = max_code(c);
    if c.len() != 5 {
        return Bull { niu: 0.0, label: "—".into(), max };
    }
    let v: Vec<f64> = c.iter().map(Card::ten).collect();
    for i in 0..5 {
        for j in i + 1..5 {
            for k in j + 1..5 {
                if (v[i] + v[j] + v[k]) % 10.0 == 0.0 {
                    let rest = (0..5).filter(|x| ![i, j, k].contains(x)).map(|x| v[x]).fold(0.0, |a: f64, b| a + b) % 10.0;
                    let niu = if rest == 0.0 { 10.0 } else { rest };
                    let label = if niu == 10.0 { "牛牛 (Bull Bull)".into() } else { format!("牛{0} (Bull {0})", num_str(niu)) };
                    return Bull { niu, label, max };
                }
            }
        }
    }
    Bull { niu: 0.0, label: "无牛 (No Bull)".into(), max }
}

struct ThreeCards {
    tier: f64,
    points: f64,
    faces: f64,
    max: f64,
    label: String,
}
impl ThreeCards {
    fn json(&self) -> Value {
        json!({ "tier": num(self.tier), "points": num(self.points), "faces": num(self.faces), "maxCard": num(self.max), "label": self.label })
    }
    fn cmp(&self, o: &ThreeCards) -> f64 {
        let last = self.max - o.max;
        [self.tier - o.tier, self.points - o.points, self.faces - o.faces].into_iter().find(|d| *d != 0.0 && !d.is_nan()).unwrap_or(last)
    }
}
/// 三公: তিনটা একই > তিনটা ছবি > পয়েন্ট
fn evaluate_three_cards(c: &[Card]) -> ThreeCards {
    let faces = c.iter().filter(|x| x.rank >= Some(11)).count();
    let points = baccarat_points(c);
    let trips = c.len() == 3 && c.iter().all(|x| x.rank == c[0].rank);
    let (tier, label) = if trips {
        (3.0, format!("炸弹 (Three {})", c[0].rank_label()))
    } else if faces == 3 {
        (2.0, "三公 (Three Faces)".into())
    } else {
        (1.0, format!("{0}点 ({0} points)", num_str(points)))
    };
    ThreeCards { tier, points, faces: faces as f64, max: max_code(c), label }
}

#[derive(Clone)]
struct Ranked {
    kind: u8,
    kickers: Vec<f64>,
    label: &'static str,
    cards: Option<Vec<String>>,
}
impl Ranked {
    fn json(&self) -> Value {
        let mut v = json!({ "type": self.kind, "kickers": self.kickers.iter().map(|k| num(*k)).collect::<Vec<_>>(), "label": self.label });
        if let Some(c) = &self.cards {
            v["cards"] = json!(c);
        }
        v
    }
    fn cmp(&self, o: &Ranked) -> f64 {
        if self.kind != o.kind {
            return f64::from(self.kind) - f64::from(o.kind);
        }
        let k = |r: &Ranked, i: usize| r.kickers.get(i).copied().filter(|x| !x.is_nan()).unwrap_or(0.0);
        (0..self.kickers.len().max(o.kickers.len())).map(|i| k(self, i) - k(o, i)).find(|d| *d != 0.0).unwrap_or(0.0)
    }
}
/// বড় থেকে ছোট; অচেনা কার্ড সবার শেষে (JS-এ undefined-এর নিয়ম)
fn sorted_high(c: &[Card]) -> Vec<Option<u8>> {
    let mut r: Vec<Option<u8>> = c.iter().map(Card::high).collect();
    r.sort_by(|a, b| b.cmp(a));
    r
}
fn is_flush(c: &[Card]) -> bool {
    c.iter().all(|x| x.suit == c[0].suit)
}

/// 炸金花 / Teen Patti
fn evaluate_three_poker(c: &[Card]) -> Ranked {
    let r = sorted_high(c);
    let (a, b, d) = (at(&r, 0), at(&r, 1), at(&r, 2));
    let flush = is_flush(c);
    let straight = if opt(a) - opt(b) == 1.0 && opt(b) - opt(d) == 1.0 {
        opt(a)
    } else if (a, b, d) == (Some(14), Some(3), Some(2)) {
        3.0
    } else {
        0.0
    };
    let all = || r.iter().map(|x| opt(*x)).collect();
    let (kind, kickers, label) = if a == b && b == d {
        (6, vec![opt(a)], "豹子 (Trio)")
    } else if straight > 0.0 && flush {
        (5, vec![straight], "顺金 (Straight Flush)")
    } else if flush {
        (4, all(), "金花 (Flush)")
    } else if straight > 0.0 {
        (3, vec![straight], "顺子 (Straight)")
    } else if a == b || b == d {
        (2, vec![opt(b), opt(if a == b { d } else { a })], "对子 (Pair)")
    } else {
        (1, all(), "单张 (High Card)")
    };
    Ranked { kind, kickers, label, cards: None }
}

fn best_of(n: usize, size: usize, mut eval: impl FnMut(&[usize]) -> Ranked) -> Option<Ranked> {
    let mut idx: Vec<usize> = (0..size).collect();
    let mut best: Option<Ranked> = None;
    if n < size {
        return None;
    }
    loop {
        let e = eval(&idx);
        if best.as_ref().map_or(true, |b| e.cmp(b) > 0.0) {
            best = Some(e);
        }
        let Some(p) = (0..size).rev().find(|p| idx[*p] < n - size + p) else { return best };
        idx[p] += 1;
        for q in p + 1..size {
            idx[q] = idx[q - 1] + 1;
        }
    }
}
fn best_three(c: &[Card]) -> Ranked {
    if c.len() <= 3 {
        return evaluate_three_poker(c);
    }
    best_of(c.len(), 3, |i| evaluate_three_poker(&[c[i[0]], c[i[1]], c[i[2]]])).unwrap_or_else(|| evaluate_three_poker(c))
}

fn evaluate_five(c: &[Card; 5]) -> Ranked {
    let r = sorted_high(c);
    let flush = is_flush(c);
    // Object.entries(counts)-এর ক্রম: সংখ্যা ছোট থেকে বড়, শেষে অচেনা (NaN)
    let mut groups: Vec<(f64, f64)> = (2..=14).map(Some).chain([None]).map(|k| (opt(k), r.iter().filter(|x| **x == k).count() as f64)).filter(|g| g.1 > 0.0).collect();
    let distinct = groups.len() == 5;
    let straight = if distinct && at(&r, 0) == Some(14) && at(&r, 1) == Some(5) && at(&r, 4) == Some(2) {
        5.0
    } else if distinct && opt(r[0]) - opt(r[4]) == 4.0 {
        opt(r[0])
    } else {
        0.0
    };
    sort_v8(&mut groups, |a, b| if b.1 != a.1 { b.1 - a.1 } else { b.0 - a.0 });
    let first = groups[0].1;
    let second = groups.get(1).map_or(0.0, |g| g.1);
    let by_group = || groups.iter().map(|g| g.0).collect();
    let all = || r.iter().map(|x| opt(*x)).collect();
    let (kind, kickers, label) = if straight > 0.0 && flush {
        (9, vec![straight], "Straight Flush")
    } else if first == 4.0 {
        (8, by_group(), "Four of a Kind")
    } else if first == 3.0 && second == 2.0 {
        (7, by_group(), "Full House")
    } else if flush {
        (6, all(), "Flush")
    } else if straight > 0.0 {
        (5, vec![straight], "Straight")
    } else if first == 3.0 {
        (4, by_group(), "Three of a Kind")
    } else if first == 2.0 && second == 2.0 {
        (3, by_group(), "Two Pair")
    } else if first == 2.0 {
        (2, by_group(), "One Pair")
    } else {
        (1, all(), "High Card")
    };
    Ranked { kind, kickers, label, cards: None }
}
fn best_poker(c: &[Card]) -> Option<Ranked> {
    best_of(c.len(), 5, |i| {
        let five = [c[i[0]], c[i[1]], c[i[2]], c[i[3]], c[i[4]]];
        Ranked { cards: Some(five.iter().map(Card::label).collect()), ..evaluate_five(&five) }
    })
}

struct Bj {
    total: f64,
    soft: bool,
    bust: bool,
    natural: bool,
}
impl Bj {
    fn json(&self) -> Value {
        json!({ "total": num(self.total), "soft": self.soft, "bust": self.bust, "blackjack": self.natural })
    }
    fn bust_text(&self) -> &'static str {
        if self.bust { " bust" } else { "" }
    }
}
fn blackjack_total(c: &[Card]) -> Bj {
    let mut aces = c.iter().filter(|x| x.rank == Some(1)).count();
    let mut total: f64 = c.iter().map(|x| if x.rank == Some(1) { 11.0 } else { x.ten() }).fold(0.0, |a: f64, b| a + b);
    while total > 21.0 && aces > 0 {
        total -= 10.0;
        aces -= 1;
    }
    Bj { total, soft: aces > 0 && total <= 21.0, bust: total > 21.0, natural: c.len() == 2 && total == 21.0 }
}

// ==================== গেম ====================

type Parsed = Result<Value, String>;

fn hand(owner: &str, code: usize, zh: &str, c: &[Card]) -> Value {
    json!({ "owner": owner, "ownerCode": code, "ownerZh": zh, "cards": list(c) })
}

fn baccarat(raw: &str) -> Value {
    let s = split(raw);
    let (b, p) = (cards(s.first()), cards(s.get(1)));
    let (bp, pp) = (baccarat_points(&b), baccarat_points(&p));
    let winner = pick(bp - pp, "banker", "player", "tie");
    let pair = |c: &[Card]| c.len() >= 2 && c[0].rank == c[1].rank;
    json!({
        "hands": [merge(hand("banker", 0, "庄", &b), json!({ "points": num(bp) })), merge(hand("player", 1, "闲", &p), json!({ "points": num(pp) }))],
        "winner": winner,
        "pairs": { "banker": pair(&b), "player": pair(&p) },
        "summary": format!("{} ({} vs {})", pick(bp - pp, "Banker wins", "Player wins", "Tie"), num_str(bp), num_str(pp))
    })
}

/// "কার্ড|ফল 1 banker 2 player 3 tie|বীমা|বীমার সময়ের কার্ড"
fn insurance_baccarat(raw: &str) -> Value {
    let s: Vec<&str> = raw.split('|').collect();
    let part = |i: usize| s.get(i).copied().unwrap_or("");
    let mut base = baccarat(part(0));
    let result = to_int(part(1));
    for (code, who) in [(1.0, "banker"), (2.0, "player"), (3.0, "tie")] {
        if result == code {
            base["winner"] = who.into();
        }
    }
    let ins = to_int(part(2));
    base["insurance"] = if ins.is_finite() {
        let state = |win: f64, lose: f64| if ins == win { "win" } else if ins == lose { "lose" } else { "tie" };
        let triggered = if part(3).is_empty() { Value::Null } else { baccarat(part(3))["hands"].take() };
        json!({ "code": num(ins), "bankerInsurance": state(1.0, 2.0), "playerInsurance": state(2.0, 1.0), "triggeredCards": triggered })
    } else {
        Value::Null
    };
    base
}

fn dragon_tiger(raw: &str) -> Value {
    let s = split(raw);
    let (d, t) = (Card::parse(s.first().copied()), Card::parse(s.get(1).copied()));
    let cmp = opt(d.rank) - opt(t.rank);
    json!({
        "hands": [hand("dragon", 0, "龙", &[d]), hand("tiger", 1, "虎", &[t])],
        "winner": pick(cmp, "dragon", "tiger", "tie"),
        "summary": format!("{} ({} vs {})", pick(cmp, "Dragon wins", "Tiger wins", "Tie"), d.label(), t.label())
    })
}

/// প্রথম কার্ড ; ব্যাংকার ; প্লেয়ার ১..৩
fn niuniu_family(raw: &str, three: bool) -> Value {
    const OWNERS: [(&str, &str); 5] = [("first_card", "头牌"), ("banker", "庄"), ("player1", "闲1"), ("player2", "闲2"), ("player3", "闲3")];
    enum H {
        Bull(Bull),
        Three(ThreeCards),
    }
    let mut hands = Vec::new();
    let mut evals: Vec<(String, Option<H>)> = Vec::new();
    for (i, seg) in split(raw).iter().enumerate() {
        let c = cards(Some(seg));
        let (owner, zh) = OWNERS.get(i).map_or_else(|| (format!("extra{i}"), ""), |o| (o.0.to_string(), o.1));
        let mut h = hand(&owner, i, zh, &c);
        let eval = (i > 0 && !c.is_empty()).then(|| if three { H::Three(evaluate_three_cards(&c)) } else { H::Bull(evaluate_bull(&c)) });
        match &eval {
            Some(H::Bull(b)) => h["hand"] = b.json(),
            Some(H::Three(t)) => h["hand"] = t.json(),
            None => {}
        }
        hands.push(h);
        evals.push((owner, eval));
    }
    let mut results = Map::new();
    if let Some((_, Some(banker))) = evals.get(1) {
        for (owner, e) in evals.iter().skip(2) {
            let cmp = match (e, banker) {
                (Some(H::Bull(p)), H::Bull(b)) => p.cmp(b),
                (Some(H::Three(p)), H::Three(b)) => p.cmp(b),
                _ => continue,
            };
            results.insert(owner.clone(), if cmp > 0.0 { "win" } else { "lose" }.into()); // সমান হলে ব্যাংকার জেতে
        }
    }
    let summary = results.iter().map(|(k, v)| format!("{k} {}", v.as_str().unwrap_or(""))).collect::<Vec<_>>().join(", ");
    json!({ "hands": hands, "playerResults": results, "winner": null, "summary": if summary.is_empty() { Value::Null } else { summary.into() } })
}

fn roulette(raw: &str) -> Parsed {
    const RED: [u8; 18] = [1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36];
    let n = to_int(raw.split([';', ':']).next().unwrap_or(""));
    if !(0.0..=36.0).contains(&n) {
        return Err("roulette number out of range".into());
    }
    let n = n as u8;
    let color = if n == 0 { "green" } else if RED.contains(&n) { "red" } else { "black" };
    let some = |v: Value| if n == 0 { Value::Null } else { v };
    Ok(json!({
        "number": n, "color": color,
        "parity": some(odd_even(n.into()).into()),
        "range": some(if n <= 18 { "low" } else { "high" }.into()),
        "dozen": some(n.div_ceil(12).into()),
        "column": some((n.wrapping_sub(1) % 3 + 1).into()),
        "winner": n.to_string(), "summary": format!("{n} {color}")
    }))
}

fn joined_ints(raw: &str) -> Vec<f64> {
    ints(Some(&raw.replace(';', ":")))
}
fn join(n: &[f64], sep: &str) -> String {
    n.iter().map(|x| num_str(*x)).collect::<Vec<_>>().join(sep)
}
fn nums(n: &[f64]) -> Value {
    n.iter().map(|x| num(*x)).collect()
}

fn sic_bo(raw: &str) -> Parsed {
    let d = joined_ints(raw);
    if d.len() != 3 || d.iter().any(|x| !(1.0..=6.0).contains(x)) {
        return Err("sic bo expects 3 dice 1..6".into());
    }
    let sum: f64 = d.iter().fold(0.0, |a: f64, b| a + b);
    let triple = d[0] == d[1] && d[1] == d[2];
    let size = if sum >= 11.0 { "big" } else { "small" };
    let unless_triple = |v: &str| if triple { Value::Null } else { v.into() };
    let doubles: Vec<u8> = (1..=6).filter(|k| d.iter().filter(|x| **x == f64::from(*k)).count() >= 2).collect();
    Ok(json!({
        "dice": nums(&d), "sum": num(sum), "triple": triple, "doubles": doubles,
        "bigSmall": unless_triple(size), "oddEven": unless_triple(odd_even(sum)),
        "winner": if triple { format!("triple_{}", num_str(d[0])) } else { size.into() },
        "summary": format!("{} = {}{}", join(&d, "-"), num_str(sum), if triple { " (triple)".into() } else { format!(" {size}") })
    }))
}

fn blackjack(raw: &str) -> Value {
    let s = split(raw);
    let (b, p) = (cards(s.first()), cards(s.get(1)));
    let (bt, pt) = (blackjack_total(&b), blackjack_total(&p));
    let winner = if pt.bust {
        "banker"
    } else if bt.bust {
        "player"
    } else if pt.natural != bt.natural {
        if pt.natural { "player" } else { "banker" }
    } else {
        pick(pt.total - bt.total, "player", "banker", "push")
    };
    json!({
        "hands": [merge(hand("banker", 0, "庄", &b), bt.json()), merge(hand("player", 1, "闲", &p), pt.json())],
        "winner": winner,
        "summary": format!("{winner} (player {}{} vs banker {}{})", num_str(pt.total), pt.bust_text(), num_str(bt.total), bt.bust_text())
    })
}

/// "banker;seat1;…;seat8", ভাগ করা হাত '&' দিয়ে (বাম&ডান)
fn new_blackjack(raw: &str, extra: &Value) -> Value {
    let segs = split(raw);
    let banker = cards(segs.first());
    let bt = blackjack_total(&banker);
    let seats: Vec<Value> = segs.iter().skip(1).enumerate().map(|(i, seg)| {
        if seg.is_empty() {
            return json!({ "seat": i + 1, "empty": true, "hands": [] });
        }
        let is_split = seg.contains('&');
        let hands: Vec<Value> = seg.split('&').enumerate().map(|(hi, h)| {
            let c = cards(Some(&h));
            let t = blackjack_total(&c);
            let result = if t.bust {
                "lose"
            } else if bt.bust {
                "win"
            } else if t.natural != bt.natural {
                if t.natural { "win" } else { "lose" }
            } else {
                pick(t.total - bt.total, "win", "lose", "push")
            };
            let (name, zh) = match (is_split, hi) {
                (false, _) => ("main", ""),
                (true, 0) => ("left", "左手"),
                (true, _) => ("right", "右手"),
            };
            merge(merge(json!({ "hand": name, "handZh": zh, "cards": list(&c) }), t.json()), json!({ "result": result }))
        }).collect();
        json!({ "seat": i + 1, "hands": hands })
    }).collect();

    let map = match &extra["blackjackResultMap"] {
        Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null),
        v => v.clone(),
    };
    let entries: Vec<(String, Value)> = match map {
        Value::Object(o) => o.into_iter().collect(),
        Value::Array(a) => a.into_iter().enumerate().map(|(i, v)| (i.to_string(), v)).collect(),
        _ => Vec::new(),
    };
    let side: Map<String, Value> = entries.into_iter().map(|(k, v)| { let e = side_bet(&k, v); (k, e) }).collect();
    json!({
        "hands": [merge(hand("banker", 0, "庄", &banker), bt.json())],
        "seats": seats, "sideBets": side, "winner": null,
        "summary": format!("banker {}{}", num_str(bt.total), bt.bust_text())
    })
}

/// "<banker কার্ড>;<player কার্ড>;<seat>-<hand>[;<বীমা 1 জিত|0 হার>]"; hand: 1 = ডান, 2 = বাম
fn side_bet(key: &str, val: Value) -> Value {
    let text = js::string(&val);
    let parts: Vec<&str> = text.split(';').collect();
    let mut place = parts.get(2).copied().unwrap_or("").split('-').map(js::number);
    let seat = place.next().unwrap_or(f64::NAN);
    let side = place.next().unwrap_or(f64::NAN);
    let (b, p) = (cards(parts.first()), cards(parts.get(1)));
    let known = &data()["BLACKJACK_BET_POINTS"][key];
    let lower = key.to_ascii_lowercase();
    let bet_type = if let Some(t) = known["type"].as_str() {
        t
    } else if key.contains("21+3") {
        "21+3"
    } else if key.contains("对子") || lower.contains("pair") {
        "pair"
    } else if key.contains("保险") || lower.contains("insur") {
        "insurance"
    } else if key.contains("21") {
        "21"
    } else {
        key
    };
    let total = |c: &[Card]| if c.is_empty() { Value::Null } else { num(blackjack_total(c).total) };
    let mut e = json!({
        "betPointId": key, "betType": bet_type, "betName": known["name"],
        "seat": num(seat),
        "hand": if side == 2.0 { "left".into() } else if side == 1.0 { "right".into() } else { Value::Null },
        "bankerCards": list(&b), "playerCards": list(&p), "bankerTotal": total(&b), "playerTotal": total(&p),
        "value": val
    });
    let result = match parts.get(3).copied().unwrap_or("") {
        "1" => Some("win"),
        "0" => Some("lose"),
        "" if parts.get(2).is_none_or(|x| x.is_empty()) => {
            if text.ends_with(";1") || text.ends_with("-1") {
                Some("win")
            } else if text.ends_with(";0") || text.ends_with("-0") {
                Some("lose")
            } else {
                None
            }
        }
        "" => None,
        _ => Some("unknown"),
    };
    if let Some(r) = result {
        e["result"] = r.into();
    }
    e
}

fn golden_flower(raw: &str) -> Value {
    let s = split(raw);
    let (d, p) = (cards(s.first()), cards(s.get(1)));
    let (dh, ph) = (evaluate_three_poker(&d), evaluate_three_poker(&p));
    let winner = pick(dh.cmp(&ph), "dragon", "phoenix", "tie");
    json!({
        "hands": [merge(hand("dragon", 0, "龙", &d), json!({ "hand": dh.json() })), merge(hand("phoenix", 1, "凤", &p), json!({ "hand": ph.json() }))],
        "winner": winner, "summary": format!("{winner} ({} vs {})", dh.label, ph.label)
    })
}

fn bull_fight(raw: &str) -> Value {
    let s = split(raw);
    let (b, r) = (cards(s.first()), cards(s.get(1)));
    let (bh, rh) = (evaluate_bull(&b), evaluate_bull(&r));
    let winner = pick(bh.cmp(&rh), "black_bull", "red_bull", "tie");
    json!({
        "hands": [merge(hand("black_bull", 0, "黑牛", &b), json!({ "hand": bh.json() })), merge(hand("red_bull", 1, "红牛", &r), json!({ "hand": rh.json() }))],
        "winner": winner, "summary": format!("{winner} ({} vs {})", bh.label, rh.label)
    })
}

fn texas(raw: &str) -> Value {
    let s = split(raw);
    let (b, p, community) = (cards(s.first()), cards(s.get(1)), cards(s.get(2)));
    let bh = best_poker(&[&b[..], &community].concat());
    let ph = best_poker(&[&p[..], &community].concat());
    let (winner, summary) = match (&bh, &ph) {
        (Some(x), Some(y)) => {
            let w = pick(x.cmp(y), "banker", "player", "tie");
            (w.into(), format!("{w} ({} vs {})", x.label, y.label).into())
        }
        _ => (Value::Null, Value::Null),
    };
    let best = |h: &Option<Ranked>| json!({ "hand": h.as_ref().map(Ranked::json) });
    let provider = |i: usize| s.get(i).filter(|x| !x.is_empty()).map_or(Value::Null, |x| list(&cards(Some(x))));
    json!({
        "hands": [merge(hand("banker", 0, "庄", &b), best(&bh)), merge(hand("player", 1, "闲", &p), best(&ph)), hand("community", 2, "公共区域", &community)],
        "providerBest": { "banker": provider(3), "player": provider(4) },
        "extraSegments": s.get(3..).unwrap_or(&[]),
        "winner": winner, "summary": summary
    })
}

fn fan_tan(raw: &str) -> Parsed {
    let n = joined_ints(raw);
    if n.len() != 3 || n.iter().any(|x| !(0.0..=7.0).contains(x)) {
        return Err("fan tan expects 3 numbers 0..7".into());
    }
    let sum: f64 = n.iter().fold(0.0, |a: f64, b| a + b);
    let result = if sum % 4.0 == 0.0 { 4.0 } else { sum % 4.0 };
    Ok(json!({ "numbers": nums(&n), "sum": num(sum), "result": num(result), "oddEven": odd_even(result), "winner": num_str(result), "summary": format!("Fan {}", num_str(result)) }))
}

fn describe_pai_gow(id: &Value) -> Value {
    let key = js::string(id);
    if id.is_null() || key.is_empty() && id.is_string() {
        return Value::Null;
    }
    match &data()["PAI_GOW_PATTERNS"][&key] {
        Value::Null => json!({ "id": key, "name": key, "rank": null }),
        p => json!({ "id": p["id"].as_str().unwrap_or(&key), "name": p["name"], "code": p["code"], "rank": p["rank"] }),
    }
}
pub fn describe_pai_gow_json(i: &Value) -> Value {
    describe_pai_gow(i)
}

fn pai_gow(raw: &str, extra: &Value) -> Value {
    const OWNERS: [(&str, &str); 4] = [("dao_men", "到门"), ("banker", "庄"), ("shun_men", "顺门"), ("chu_men", "出门")];
    let patterns: Vec<Value> = match &extra["patterns"] {
        Value::Array(a) => a.clone(),
        Value::String(s) => s.split([';', ',']).map(Value::from).collect(),
        _ => Vec::new(),
    };
    let names = &data()["PAI_GOW_TILES"];
    let hands: Vec<Value> = split(raw).iter().enumerate().map(|(i, seg)| {
        let (owner, zh) = OWNERS.get(i).map_or_else(|| (format!("seat{i}"), ""), |o| (o.0.to_string(), o.1));
        let tiles: Vec<Value> = ints(Some(seg)).into_iter().map(|t| {
            let valid = (1.0..=21.0).contains(&t);
            json!({ "value": num(t), "valid": valid, "name": if valid { names[t as usize].clone() } else { Value::Null } })
        }).collect();
        json!({ "owner": owner, "ownerCode": i, "ownerZh": zh, "tiles": tiles, "pattern": patterns.get(i).map_or(Value::Null, describe_pai_gow) })
    }).collect();
    let mut results = Map::new();
    if let Some(banker) = hands.get(1).and_then(|h| h["pattern"]["rank"].as_i64()) {
        for (i, h) in hands.iter().enumerate() {
            if let (true, Some(rank)) = (i != 1, h["pattern"]["rank"].as_i64()) {
                results.insert(js::string(&h["owner"]), if rank > banker { "win" } else { "lose" }.into());
            }
        }
    }
    json!({ "hands": hands, "playerResults": results, "winner": null, "summary": null })
}

fn sedie(raw: &str) -> Parsed {
    let n = to_int(raw);
    if !(0.0..=4.0).contains(&n) {
        return Err("sedie expects 0..4".into());
    }
    let (red, white) = (n as u8, 4 - n as u8);
    Ok(json!({
        "red": red, "white": white, "oddEven": odd_even(n), "winner": format!("{red}red_{white}white"),
        "summary": format!("{red} red / {white} white ({})", if red % 2 == 1 { "单 odd" } else { "双 even" })
    }))
}

fn andar_bahar(raw: &str) -> Value {
    let s = split(raw);
    let joker = Card::parse(s.first().copied());
    let (a, b) = (cards(s.get(1)), cards(s.get(2)));
    let last = |c: &[Card]| c.last().is_some_and(|x| x.rank == joker.rank);
    let any = |c: &[Card]| c.iter().any(|x| x.rank == joker.rank);
    let winner = match (last(&a), last(&b)) {
        (true, false) => Some("andar"),
        (false, true) => Some("bahar"),
        _ if any(&a) => Some("andar"),
        _ if any(&b) => Some("bahar"),
        _ => None,
    };
    json!({
        "joker": joker.json(),
        "hands": [hand("andar", 0, "安达", &a), hand("bahar", 1, "巴哈", &b)],
        "winner": winner, "totalCardsDealt": a.len() + b.len(),
        "summary": winner.map(|w| format!("{w} wins (joker {})", joker.label()))
    })
}

fn teen_patti(raw: &str) -> Value {
    let s = split(raw);
    let (a, b, bonus) = (cards(s.first()), cards(s.get(1)), cards(s.get(2)));
    let (ha, hb) = (best_three(&a), best_three(&b));
    let cmp = ha.cmp(&hb);
    json!({
        "hands": [
            { "owner": "A", "ownerCode": 0, "cards": list(&a), "hand": ha.json() },
            { "owner": "B", "ownerCode": 1, "cards": list(&b), "hand": hb.json() },
            hand("bonus6", 2, "红利6", &bonus)
        ],
        "winner": pick(cmp, "A", "B", "tie"),
        "summary": format!("{} ({} vs {})", pick(cmp, "Player A wins", "Player B wins", "Tie"), ha.label, hb.label)
    })
}

fn rolling_ball(raw: &str) -> Parsed {
    let o = joined_ints(raw);
    if o.is_empty() || o.iter().any(|x| !(1.0..=8.0).contains(x)) {
        return Err("rolling ball expects balls 1..8".into());
    }
    let place = |i: usize| o.get(i).map_or(Value::Null, |x| num(*x));
    let text = |i: usize| o.get(i).map_or("undefined".into(), |x| num_str(*x));
    Ok(json!({
        "order": nums(&o), "champion": place(0), "runnerUp": place(1), "third": place(2), "winner": text(0),
        "summary": format!("1st {}, 2nd {}, 3rd {}", text(0), text(1), text(2))
    }))
}

fn mark_six(raw: &str) -> Parsed {
    const RED: [u8; 17] = [1, 2, 7, 8, 12, 13, 18, 19, 23, 24, 29, 30, 34, 35, 40, 45, 46];
    const BLUE: [u8; 16] = [3, 4, 9, 10, 14, 15, 20, 25, 26, 31, 36, 37, 41, 42, 47, 48];
    let n = joined_ints(raw);
    if n.len() != 7 || n.iter().any(|x| !(1.0..=49.0).contains(x)) {
        return Err("mark six expects 7 numbers 1..49".into());
    }
    let special = n[6] as u8;
    let wave = if RED.contains(&special) { "red" } else if BLUE.contains(&special) { "blue" } else { "green" };
    Ok(json!({
        "regular": nums(&n[..6]), "special": special,
        "specialInfo": { "bigSmall": if special >= 25 { "big" } else { "small" }, "oddEven": odd_even(n[6]), "wave": wave },
        "winner": special.to_string(), "summary": format!("{} + {special}", join(&n[..6], " "))
    }))
}

/// "d1:d2:…;b:o;b:o;…" — প্রতিটা অবস্থানে 大/小 ও 单/双 (1 = বড়/বিজোড়)
fn digit_lottery(raw: &str, expected: usize) -> Parsed {
    let s = split(raw);
    let d = ints(s.first().copied());
    if d.len() != expected {
        return Err(format!("expected {expected} digits"));
    }
    let positions: Vec<Value> = d.iter().enumerate().map(|(i, x)| {
        let flags = ints(s.get(i + 1).copied());
        let big = flags.first().map_or(*x >= 5.0, |f| *f == 1.0);
        let odd = flags.get(1).map_or(x % 2.0 == 1.0, |f| *f == 1.0);
        json!({ "position": i + 1, "digit": num(*x), "bigSmall": if big { "big" } else { "small" }, "bigSmallZh": if big { "大" } else { "小" },
            "oddEven": if odd { "odd" } else { "even" }, "oddEvenZh": if odd { "单" } else { "双" } })
    }).collect();
    Ok(json!({ "digits": nums(&d), "positions": positions, "sum": num(d.iter().fold(0.0, |a: f64, b| a + b)), "winner": join(&d, ""), "summary": join(&d, " ") }))
}

/// "কার্ড & বজ্র কার্ড card:mult;… & বাজির ঘর spot:max;… & গুণক m1:m2…"
fn lightning(raw: &str, dragon: bool) -> Value {
    let p: Vec<&str> = raw.split('&').collect();
    let part = |i: usize| p.get(i).copied().unwrap_or("");
    let pairs = |s: &str, f: &dyn Fn(&str, Value) -> Value| -> Value {
        s.split(';').filter(|x| !x.is_empty()).map(|x| {
            let mut kv = x.split(':').map(js::trim);
            let k = kv.next().unwrap_or("");
            f(k, kv.next().map_or(Value::Null, |v| num(js::number(v))))
        }).collect()
    };
    let base = if dragon { dragon_tiger(part(0)) } else { baccarat(part(0)) };
    let multipliers: Vec<Value> = part(3).split([';', ':', ',']).map(js::trim).filter(|x| !x.is_empty()).map(|x| num(js::number(x))).collect();
    merge(base, json!({
        "lightningCards": pairs(part(1), &|c, m| json!({ "card": Card::parse(Some(c)).json(), "multiplier": m })),
        "betSpots": pairs(part(2), &|s, m| json!({ "spot": s, "maxPayout": m })),
        "multipliers": multipliers, "lightning": true
    }))
}

// ==================== প্রবেশপথ ====================

fn dispatch(kind: &str, raw: &str, extra: &Value) -> Option<Parsed> {
    Some(match kind {
        "baccarat" => Ok(baccarat(raw)),
        "baccarat_insurance" => Ok(insurance_baccarat(raw)),
        "dragon_tiger" => Ok(dragon_tiger(raw)),
        "niuniu" => Ok(niuniu_family(raw, false)),
        "three_cards" => Ok(niuniu_family(raw, true)),
        "roulette" => roulette(raw),
        "sicbo" => sic_bo(raw),
        "blackjack" => Ok(blackjack(raw)),
        "new_blackjack" => Ok(new_blackjack(raw, extra)),
        "golden_flower" => Ok(golden_flower(raw)),
        "bull_fight" => Ok(bull_fight(raw)),
        "texas_holdem" => Ok(texas(raw)),
        "fantan" => fan_tan(raw),
        "paigow" => Ok(pai_gow(raw, extra)),
        "sedie" => sedie(raw),
        "andar_bahar" => Ok(andar_bahar(raw)),
        "teen_patti" => Ok(teen_patti(raw)),
        "rolling_ball" => rolling_ball(raw),
        "mark_six" => mark_six(raw),
        "lottery_5d" => digit_lottery(raw, 5),
        "lottery_3d" => digit_lottery(raw, 3),
        "lightning" => Ok(lightning(raw, false)),
        "lightning_dragon_tiger" => Ok(lightning(raw, true)),
        _ => return None,
    })
}

/// { kind, raw: string, extra } — ভুল ডেটায় { kind, raw, error }
pub fn parse_result(i: &Value) -> Value {
    let kind = i["kind"].as_str().unwrap_or("");
    let raw = i["raw"].as_str().unwrap_or("");
    let extra = &i["extra"];
    let head = json!({ "kind": i["kind"], "raw": raw });
    match dispatch(kind, js::trim(raw), extra) {
        None => merge(head, json!({ "error": "unsupported_game" })),
        Some(Err(e)) => merge(head, json!({ "error": e })),
        Some(Ok(v)) => {
            let mut out = merge(head, v);
            for key in ["text", "points"] {
                if js::truthy(&extra[key]) {
                    out[key] = js::string(&extra[key]).into();
                }
            }
            out
        }
    }
}

/// { gameTypeId, gameTypeName, overrides: LIVE_GAME_TYPE_MAP-এর লেখা } → kind | null
pub fn resolve_game_kind(i: &Value) -> Value {
    if let Some(id) = i["gameTypeId"].as_str() {
        let overrides: Value = serde_json::from_str(i["overrides"].as_str().unwrap_or("{}")).unwrap_or(Value::Null);
        if let Some(kind) = overrides[id].as_str() {
            if data()["PARSER_KINDS"].as_array().is_some_and(|k| k.iter().any(|x| x == kind)) {
                return kind.into();
            }
        }
        if let Some(kind) = data()["GAME_TYPE_IDS"][id].as_str() {
            return kind.into();
        }
    }
    let name = i["gameTypeName"].as_str().unwrap_or("");
    rules().iter().find(|(re, _)| re.is_match(name)).map_or(Value::Null, |(_, kind)| (*kind).into())
}

/// চীনা ও ইংরেজি নাম থেকে; সবচেয়ে নির্দিষ্টটা আগে
fn rules() -> &'static Vec<(Regex, &'static str)> {
    static R: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    R.get_or_init(|| {
        [
            ("闪电.*龙虎|lightning.*dragon", "lightning_dragon_tiger"),
            ("闪电|lightning", "lightning"),
            ("新21|new.?black.?jack", "new_blackjack"),
            ("21点|black.?jack", "blackjack"),
            ("印度炸金花|teen.?patti", "teen_patti"),
            ("炸金花|golden.?flower|win.?three", "golden_flower"),
            ("斗牛|bull.?fight", "bull_fight"),
            ("牛牛|niu|bull", "niuniu"),
            ("三公|three.?cards?", "three_cards"),
            ("龙虎|dragon", "dragon_tiger"),
            ("轮盘|roulette", "roulette"),
            ("骰宝|sic.?bo|dice", "sicbo"),
            ("德州|texas|hold.?em", "texas_holdem"),
            ("番摊|fan.?tan", "fantan"),
            ("牌九|pai.?gow", "paigow"),
            ("色碟|sedie|xoc", "sedie"),
            ("安达|andar|bahar", "andar_bahar"),
            ("滚球|rolling|ball", "rolling_ball"),
            ("六合彩|mark.?six", "mark_six"),
            ("5d", "lottery_5d"),
            ("3d", "lottery_3d"),
            ("百家乐|baccarat", "baccarat"),
        ]
        .into_iter()
        .map(|(p, k)| (Regex::new(&format!("(?i){}", p.replace('.', r"[^\n\r\x{2028}\x{2029}]"))).expect("name rule"), k))
        .collect()
    })
}

/// [কোড,…] → [কার্ড,…]; কোড লেখা বা সংখ্যা দুটোই চলে
pub fn decode_cards_json(i: &Value) -> Value {
    i.as_array().into_iter().flatten().map(|c| Card::from_code(to_int(&js::string(c))).json()).collect()
}
/// [কোড,…] → { niu, label, maxCard }
pub fn evaluate_bull_json(i: &Value) -> Value {
    let c: Vec<Card> = i.as_array().into_iter().flatten().map(|c| Card::from_code(c.as_f64().unwrap_or(f64::NAN))).collect();
    evaluate_bull(&c).json()
}
