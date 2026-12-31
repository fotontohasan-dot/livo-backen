//! user পেজসমূহ native Rust-এ; registration partials.rs-এ।

pub(crate) mod night1 {
//! night batch 1 user পেজ — partials.rs থেকে সরানো, আচরণ হুবহু একই।
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                       t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "accumulator" => {
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz47-1 { padding: 16px; padding-bottom: 120px; max-width: 600px; margin: 0 auto; }\n  .dz47-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz47-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz47-4 { background: var(--grad-primary); border-radius: 16px; padding: 16px; margin-bottom: 16px; text-align: center; }\n  .dz47-5 { color: var(--text-white); font-size: 15px; font-weight: bold; }\n  .dz47-6 { color: rgba(255,255,255,0.9); font-size: 12px; margin-top: 4px; }\n  .dz47-7 { color: var(--text-muted); font-size: 13px; margin-bottom: 10px; }\n  .dz47-8 { background: rgba(255,255,255,0.05); border-radius: 12px; padding: 14px; margin-bottom: 12px; }\n  .dz47-9 { color: var(--text-main); font-size: 14px; font-weight: 600; margin-bottom: 10px; }\n  .dz47-10 { color: var(--text-muted); font-size: 11px; }\n  .dz47-11 { color: var(--text-muted); font-size: 12px; margin-bottom: 5px; }\n  .dz47-12 { background: #1e1e1e; border: 1px solid #333; color: #fff; border-radius: 8px; padding: 8px 12px; font-size: 12px; cursor: pointer; }\n  .dz47-13 { color: #f59e0b; font-weight: bold; }\n  .dz47-14 { background: rgba(255,255,255,0.05); border-radius: 12px; padding: 30px; text-align: center; color: var(--text-muted); }\n  .dz47-15 { color: var(--text-main); font-weight: bold; margin-bottom: 10px; }\n  .dz47-16 { background: rgba(255,255,255,0.05); border-radius: 12px; padding: 14px; margin-bottom: 10px; }\n  .dz47-17 { color: var(--text-main); font-size: 13px; font-weight: 600; }\n  .dz47-18 { color: #f59e0b; }\n  .dz47-19 { position: fixed; bottom: 60px; left: 0; right: 0; background: #111; border-top: 2px solid #f59e0b; padding: 14px 16px; display: none; z-index: 100; max-width: 600px; margin: 0 auto; }\n  .dz47-20 { color: var(--text-main); font-weight: bold; font-size: 14px; }\n  .dz47-21 { background: none; border: none; color: var(--red-text); font-size: 12px; cursor: pointer; }\n  .dz47-22 { max-height: 120px; overflow-y: auto; margin-bottom: 8px; }\n  .dz47-23 { flex: 1; background: #1e1e1e; border: 1px solid #333; color: #fff; padding: 10px; border-radius: 8px; }\n  .dz47-24 { background: #f59e0b; color: #000; border: none; border-radius: 8px; padding: 10px 16px; font-weight: bold; font-size: 13px; cursor: pointer; }\n  .dz47-25 { color: var(--text-muted); font-size: 11px; margin-top: 6px; text-align: center; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im47-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im47-2 { margin-bottom: 8px; }\n  .im47-3 { display: flex; flex-wrap: wrap; gap: 6px; }\n  .im47-4 { margin-top: 24px; }\n  .im47-5 { display: flex; justify-content: space-between; margin-bottom: 6px; }\n  .im47-6 { margin-top: 8px; }\n  .im47-7 { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }\n  .im47-8 { display: flex; gap: 8px; align-items: center; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container dz47-1\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  <div class=\"im47-1\">\n    <a class=\"dz47-2\" href=\"/matches\">←</a>\n    <h1 class=\"dz47-3\">🎯 ";
            out += &(te("accumulator_bet"));
            out += "</h1>\n  </div>\n\n  <!-- ব্যানার -->\n  <div class=\"dz47-4\">\n    <div class=\"dz47-5\">";
            out += &(te("accumulator_desc"));
            out += "</div>\n    <div class=\"dz47-6\">\n      ";
            out += &(te("accumulator_boost_msg"));
            out += "\n    </div>\n  </div>\n\n  ";
            if (truthy(get(&l, "matches")) && get(&l, "matches").as_array().map_or(0, |a| a.len()) > 0) {
            out += "\n    <div class=\"dz47-7\">";
            out += &(te("select_selection_msg"));
            out += "</div>\n\n    ";
            for m in get(&l, "matches").as_array().cloned().unwrap_or_default() { let m = &m;
            out += "\n      <div class=\"dz47-8\">\n        <div class=\"dz47-9\">";
            out += &(esc(get(m, "title")));
            out += " <span class=\"dz47-10\">(";
            out += &(esc(get(m, "sport")));
            out += ")</span></div>\n        ";
            for mk in get(m, "markets").as_array().cloned().unwrap_or_default() { let mk = &mk;
            let runners: Vec<Value> = match get(mk, "odds") { Value::Object(o) => o.keys().map(|k| json!(k)).collect(), Value::Array(a) => (0..a.len()).map(|i| json!(i.to_string())).collect(), _ => Vec::new() };
            out += "\n          <div class=\"im47-2\">\n            <div class=\"dz47-11\">";
            out += &(esc(get(mk, "market_name")));
            out += "</div>\n            <div class=\"im47-3\">\n              ";
            for rn in runners { let rn = &rn;
            let odd = get(get(mk, "odds"), &text(rn)).clone(); let odd = &odd;
            out += "\n                <button type=\"button\" class=\"acca-pick dz47-12\" data-match=\"";
            out += &(esc(get(m, "match_id")));
            out += "\" data-market=\"";
            out += &(esc(get(mk, "market_id")));
            out += "\" data-mname=\"";
            out += &(esc(get(mk, "market_name")));
            out += "\" data-runner=\"";
            out += &(esc(rn));
            out += "\" data-odd=\"";
            out += &(esc(&odd));
            out += "\">\n                  ";
            out += &(esc(rn));
            out += " <span class=\"dz47-13\">";
            out += &(esc(&odd));
            out += "</span>\n                </button>\n              ";
            }
            out += "\n            </div>\n          </div>\n        ";
            }
            out += "\n      </div>\n    ";
            }
            out += "\n  ";
            } else {
            out += "\n    <div class=\"dz47-14\">\n      ";
            out += &(te("no_open_markets_msg"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <!-- আমার অ্যাকুমুলেটর হিস -->\n  ";
            if (truthy(get(&l, "myAccas")) && get(&l, "myAccas").as_array().map_or(0, |a| a.len()) > 0) {
            out += "\n    <div class=\"im47-4\">\n      <div class=\"dz47-15\">📜 ";
            out += &(te("my_accumulators"));
            out += "</div>\n      ";
            for a in get(&l, "myAccas").as_array().cloned().unwrap_or_default() { let a = &a;
            let color = match get(a, "status").as_str() { Some("won") => "#10b981", Some("lost") => "#ef4444", Some("void") => "#94a3b8", _ => "#f59e0b" }.to_string();
            let label = match get(a, "status").as_str() { Some("won") => t("won"), Some("lost") => t("lost"), Some("void") => t("status_void"), _ => t("running") };
            out += "\n        <div class=\"dz47-16\">\n          <div class=\"im47-5\">\n            <span class=\"dz47-17\">";
            out += &(esc(get(a, "selection_count")));
            out += " ";
            out += &(te("selections_label"));
            out += " ";
            out += &(esc(&json!((if js_num(Some(get(a, "boost_percent"))) > 0.0 { format!("{}{}", "(+".to_string(), format!("{}{}", text(get(a, "boost_percent")), format!("{}{}", "% ".to_string(), format!("{}{}", t("boost_label"), ")".to_string())))) } else { "".to_string() }))));
            out += "</span>\n            <span style=\"color:";
            out += &(esc(&json!(color.clone())));
            out += ";font-size:12px;font-weight:bold;\">";
            out += &(esc(&json!(label.clone())));
            out += "</span>\n          </div>\n          <div class=\"dz47-10\">\n            ";
            out += &(te("stake_label"));
            out += ": ";
            out += &(esc(get(a, "stake")));
            out += " · ";
            out += &(te("total_odds_label"));
            out += ": ";
            out += &(esc(get(a, "total_odd")));
            out += " · ";
            out += &(te("potential_win_label"));
            out += ": <span class=\"dz47-18\">";
            out += &(esc(get(a, "potential_win")));
            out += "</span>\n          </div>\n          <div class=\"im47-6\">\n            ";
            for s in get(a, "selections").as_array().cloned().unwrap_or_default() { let s = &s;
            let sc = match get(s, "status").as_str() { Some("won") => "#10b981", Some("lost") => "#ef4444", _ => "#94a3b8" }.to_string();
            out += "\n              <div style=\"font-size:11px;color:";
            out += &(esc(&json!(sc.clone())));
            out += ";padding:2px 0;\">• ";
            out += &(esc(get(&s, "market_name")));
            out += " — ";
            out += &(esc(get(&s, "runner")));
            out += " (";
            out += &(esc(get(&s, "odd")));
            out += ")";
            out += &(esc(&json!((if get(&s, "status").as_str() == Some("void") { format!("{}{}", " — ".to_string(), t("status_void")) } else { "".to_string() }))));
            out += "</div>\n            ";
            }
            out += "\n          </div>\n        </div>\n      ";
            }
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n\n<!-- বট স্লিপ (নিচে ভাসমান) -->\n<div class=\"dz47-19\" id=\"betSlip\">\n  <div class=\"im47-7\">\n    <span class=\"dz47-20\">";
            out += &(te("bet_slip"));
            out += " (<span id=\"slipCount\">0</span>)</span>\n    <button class=\"dz47-21\" data-acca-action=\"clear\">";
            out += &(te("clear_all"));
            out += "</button>\n  </div>\n  <div class=\"dz47-22\" id=\"slipItems\"></div>\n  <div class=\"im47-8\">\n    <input class=\"dz47-23\" type=\"number\" id=\"slipStake\" placeholder=\"";
            out += &(te("stake_placeholder_short"));
            out += "\" min=\"10\">\n    <button class=\"dz47-24\" data-acca-action=\"place\">";
            out += &(te("place_bet"));
            out += "</button>\n  </div>\n  <div class=\"dz47-25\" id=\"slipInfo\"></div>\n</div>\n\n<script type=\"application/json\" id=\"accumulatorConfig\">";
            out += &(json_safe(json!({"minStake": t("min_stake_msg"), "minSelections": t("min_selections_msg"), "totalOdds": t("total_odds_label"), "boost": t("boost_label"), "potentialWin": t("potential_win_label"), "error": t("server_error")})));
            out += "</script>\n<script src=\"/js/views/accumulator.js\"></script>\n";
            out += &(inc(root, &l, lang, stamp, "partials-footer", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "my-bets" => {
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .mbp { max-width: 860px; margin: 0 auto; padding: 14px 14px 96px; }\n  .mbp-title { font-size: 1.6rem; font-weight: 800; margin: 0 0 4px; color: var(--text-main); }\n  .mbp-sub { color: var(--text-muted); font-size: 0.85rem; margin: 0 0 14px; }\n  .mbp-tabs { display: flex; gap: 8px; overflow-x: auto; padding-bottom: 6px; margin-bottom: 12px; -webkit-overflow-scrolling: touch; scrollbar-width: none; }\n  .mbp-tabs::-webkit-scrollbar { display: none; }\n  .mbp-tab { flex: 0 0 auto; display: inline-flex; align-items: center; gap: 6px; padding: 8px 14px; border-radius: 999px; border: 1px solid var(--border-glass); background: var(--bg-card); color: var(--text-muted); font-weight: 700; font-size: 0.82rem; cursor: pointer; white-space: nowrap; }\n  .mbp-tab.active { background: var(--gold); border-color: var(--gold); color: #fff; }\n  .mbp-count { min-width: 20px; padding: 1px 6px; border-radius: 999px; background: rgba(127,127,127,.22); font-size: 0.72rem; text-align: center; }\n  .mbp-tab.active .mbp-count { background: rgba(255,255,255,.28); }\n  .mbp-list { display: flex; flex-direction: column; gap: 10px; }\n  .mbp-card { background: var(--bg-card); border: 1px solid var(--border-glass); border-left: 4px solid var(--text-muted); border-radius: 12px; padding: 12px 14px; }\n  .mbp-card.open { border-left-color: #f59e0b; }\n  .mbp-card.won { border-left-color: var(--green); }\n  .mbp-card.lost { border-left-color: var(--red-text); }\n  .mbp-card.void { border-left-color: var(--text-muted); }\n  .mbp-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; margin-bottom: 8px; }\n  .mbp-match { font-weight: 800; color: var(--text-main); font-size: 0.98rem; word-break: break-word; }\n  .mbp-meta { color: var(--text-muted); font-size: 0.74rem; margin-top: 2px; }\n  .mbp-badge { flex: 0 0 auto; padding: 3px 10px; border-radius: 999px; font-size: 0.72rem; font-weight: 800; background: rgba(127,127,127,.2); color: var(--text-main); }\n  .mbp-badge.open { background: rgba(245,158,11,.2); color: #d97706; }\n  .mbp-badge.won { background: rgba(16,185,129,.2); color: var(--green); }\n  .mbp-badge.lost { background: rgba(214,40,40,.16); color: var(--red-text); }\n  .mbp-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px 14px; }\n  .mbp-cell { min-width: 0; }\n  .mbp-cell.wide { grid-column: 1 / -1; }\n  .mbp-label { display: block; font-size: 0.68rem; text-transform: uppercase; letter-spacing: .04em; color: var(--text-muted); }\n  .mbp-value { display: block; font-weight: 700; color: var(--text-main); font-size: 0.88rem; word-break: break-word; }\n  .mbp-tag { display: inline-block; margin-right: 6px; padding: 1px 7px; border-radius: 6px; font-size: 0.68rem; font-weight: 800; background: rgba(59,130,246,.18); color: var(--text-accent); }\n  .mbp-tag.lay { background: rgba(244,166,184,.25); color: #db6a8a; }\n  .mbp-tag.demo { background: rgba(127,127,127,.22); color: var(--text-muted); }\n  .mbp-state { text-align: center; padding: 38px 16px; color: var(--text-muted); border: 1px dashed var(--border-glass); border-radius: 12px; }\n  .mbp-btn { display: inline-block; margin-top: 12px; padding: 9px 18px; border-radius: 10px; border: 1px solid var(--gold); background: transparent; color: var(--gold); font-weight: 800; cursor: pointer; text-decoration: none; }\n  .mbp-more { display: block; margin: 14px auto 0; }\n  .mbp-spin { display: inline-block; width: 22px; height: 22px; border: 3px solid var(--border-glass); border-top-color: var(--gold); border-radius: 50%; animation: mbp-rot .8s linear infinite; margin-bottom: 8px; }\n  @keyframes mbp-rot { to { transform: rotate(360deg); } }\n  @media (min-width: 700px) { .mbp-grid { grid-template-columns: repeat(4, minmax(0, 1fr)); } .mbp-cell.wide { grid-column: span 2; } }\n  @media (prefers-reduced-motion: reduce) { .mbp-spin { animation: none; } }\n</style>\n\n<main class=\"mbp\" id=\"mbpRoot\">\n  <h1 class=\"mbp-title\">";
            out += &(te("my_bets"));
            out += "</h1>\n  <p class=\"mbp-sub\">";
            out += &(te("mybets_subtitle"));
            out += "</p>\n\n  <div class=\"mbp-tabs\" role=\"tablist\" aria-label=\"";
            out += &(te("my_bets"));
            out += "\">\n    <button type=\"button\" class=\"mbp-tab active\" role=\"tab\" aria-selected=\"true\" data-tab=\"all\"><span>";
            out += &(te("mybets_tab_all"));
            out += "</span><span class=\"mbp-count\" data-count=\"total\"></span></button>\n    <button type=\"button\" class=\"mbp-tab\" role=\"tab\" aria-selected=\"false\" data-tab=\"open\"><span>";
            out += &(te("mybets_tab_open"));
            out += "</span><span class=\"mbp-count\" data-count=\"open\"></span></button>\n    <button type=\"button\" class=\"mbp-tab\" role=\"tab\" aria-selected=\"false\" data-tab=\"won\"><span>";
            out += &(te("mybets_tab_won"));
            out += "</span><span class=\"mbp-count\" data-count=\"won\"></span></button>\n    <button type=\"button\" class=\"mbp-tab\" role=\"tab\" aria-selected=\"false\" data-tab=\"lost\"><span>";
            out += &(te("mybets_tab_lost"));
            out += "</span><span class=\"mbp-count\" data-count=\"lost\"></span></button>\n    <button type=\"button\" class=\"mbp-tab\" role=\"tab\" aria-selected=\"false\" data-tab=\"void\"><span>";
            out += &(te("mybets_tab_void"));
            out += "</span><span class=\"mbp-count\" data-count=\"void\"></span></button>\n  </div>\n\n  <div class=\"mbp-list\" id=\"mbpList\" aria-live=\"polite\"></div>\n  <div id=\"mbpState\"></div>\n  <button type=\"button\" class=\"mbp-btn mbp-more\" id=\"mbpMore\" hidden>";
            out += &(te("mybets_load_more"));
            out += "</button>\n</main>\n\n<script type=\"application/json\" id=\"myBetsConfig\">";
            out += &(json_safe(json!({"loading": t("mybets_loading"), "error": t("mybets_error"), "retry": t("mybets_retry"), "sessionExpired": t("mybets_session_expired"), "browse": t("mybets_browse"), "loadMore": t("mybets_load_more"), "empty": {"all": t("mybets_empty_all"), "open": t("mybets_empty_open"), "won": t("mybets_empty_won"), "lost": t("mybets_empty_lost"), "void": t("mybets_empty_void")}, "status": {"open": t("mybets_status_open"), "won": t("mybets_status_won"), "lost": t("mybets_status_lost"), "void": t("mybets_status_void")}, "result": {"pending": t("mybets_result_pending"), "won": t("mybets_result_won"), "lost": t("mybets_result_lost"), "void": t("mybets_result_void")}, "labels": {"betId": t("mybets_bet_id"), "match": t("mybets_match"), "matchTime": t("mybets_match_time"), "selection": t("mybets_selection"), "market": t("mybets_market"), "odds": t("mybets_odds"), "stake": t("mybets_stake"), "liability": t("mybets_liability"), "potential": t("mybets_potential"), "result": t("mybets_result"), "placed": t("mybets_placed"), "back": t("mybets_back"), "lay": t("mybets_lay"), "demo": t("mybets_demo"), "timeTbd": t("mybets_time_tbd")}})));
            out += "</script>\n<script src=\"/js/views/my-bets.js\"></script>\n\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n";
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "partials-floating-promo", json!({})));
            out += "\n</body>\n</html>\n";
            out
        }
        "partials-announcements" => {
            let ann_all: Vec<Value> = if truthy(get(&l, "activeAnnouncements")) { get(&l, "activeAnnouncements").as_array().cloned().unwrap_or_default() } else { Vec::new() };
            let ann_lang = if l.get("lang").is_some() { text(get(&l, "lang")) } else { "bn".to_string() };
            let banners: Vec<Value> = ann_all.iter().filter(|a| get(a, "type").as_str() == Some("banner")).cloned().collect();
            let scrolling: Vec<Value> = ann_all.iter().filter(|a| get(a, "type").as_str() == Some("scrolling")).cloned().collect();
            let popups: Vec<Value> = ann_all.iter().filter(|a| get(a, "type").as_str() == Some("popup")).cloned().collect();
            let ticker_msgs: Vec<Value> = { let mut msgs: Vec<Value> = scrolling.iter().map(|a| if ann_lang == "en" && truthy(get(a, "message_en")) { get(a, "message_en").clone() } else { get(a, "message_bn").clone() }).collect();
                if msgs.is_empty() { msgs = [t("ann_ticker_1"), t("ann_ticker_2"), t("ann_ticker_3")].into_iter().filter(|s| !s.is_empty()).map(|s| json!(s)).collect(); } msgs };
            let mut out = String::new();
            {
            out += "\n  ";
            for a in banners { let a = &a;
            out += "\n    <div class=\"bet420-announce-banner dz4-1\" data-ann-id=\"";
            out += &(esc(get(a, "id")));
            out += "\">\n      <span><i class=\"fas fa-bullhorn dz4-2\"></i>";
            out += &(esc(&json!((if (ann_lang == "en" && truthy(get(a, "title_en"))) { text(get(a, "title_en")) } else { (if truthy(get(a, "title_bn")) { text(get(a, "title_bn")) } else { "".to_string() }) }))));
            out += " — ";
            out += &(esc(&json!((if (ann_lang == "en" && truthy(get(a, "message_en"))) { text(get(a, "message_en")) } else { text(get(a, "message_bn")) }))));
            out += "</span>\n      <button class=\"dz4-3\" data-dismiss-announcement=\"";
            out += &(esc(get(a, "id")));
            out += "\" data-dismiss-target=\".bet420-announce-banner\">&times;</button>\n    </div>\n  ";
            }
            out += "\n\n  ";
            out += "\n  ";
            if ticker_msgs.len() > 0 {
            out += "\n    <div class=\"bk-ticker\" id=\"bkTicker\">\n      <div class=\"bk-ticker-bell\"><i class=\"fas fa-bell\"></i></div>\n      <div class=\"bk-ticker-track\">\n        <div class=\"bk-ticker-text\" id=\"bkNotice\">\n          ";
            for (i, m) in ticker_msgs.clone().into_iter().enumerate() { let m = &m;
            out += "<span>";
            out += &(esc(m));
            out += "</span>";
            if (i as f64) < (ticker_msgs.len() as f64 - 1.0) {
            out += "<span class=\"bk-ticker-sep\">&nbsp;&nbsp;★&nbsp;&nbsp;</span>";
            }
            }
            out += "\n        </div>\n      </div>\n      ";
            if !(truthy(get(&l, "inApp"))) {
            out += "<a href=\"/app/download\" class=\"bk-ticker-app\"><i class=\"fas fa-download\"></i> APP</a>";
            }
            out += "\n    </div>\n    <style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz4-1 { background: linear-gradient(90deg,#1a1a1a,#2a2205); border-bottom: 1px solid rgba(234,179,8,0.35); color: #fff; padding: 10px 16px; font-size: 13px; display: flex; align-items: center; justify-content: space-between; gap: 10px; }\n  .dz4-2 { color: var(--gold,#EAB308); margin-right: 6px; }\n  .dz4-3 { background: none; border: none; color: var(--text-muted); cursor: pointer; font-size: 15px; }\n  .dz4-4 { display: inline-block; padding-left: 100%; animation: bet420ScrollAnnounce 28s linear infinite; color: #EAB308; font-size: 12.5px; font-weight: 600; }\n  .dz4-5 { cursor: default; }\n  .dz4-6 { position: fixed; inset: 0; background: rgba(0,0,0,0.55); -webkit-backdrop-filter: blur(8px); backdrop-filter: blur(8px); z-index: 99998; display: flex; align-items: center; justify-content: center; padding: 20px; }\n  .dz4-7 { background: #17181d; border: 1px solid rgba(234,179,8,0.35); border-radius: 20px; max-width: 420px; width: 100%; padding: 24px; text-align: center; }\n  .dz4-8 { color: var(--gold,#EAB308); font-size: 30px; margin-bottom: 12px; }\n  .dz4-9 { color: #fff; font-size: 17px; font-weight: 800; margin: 0 0 8px; }\n  .dz4-10 { color: #cbd5e1; font-size: 13.5px; margin: 0 0 18px; line-height: 1.6; }\n  .dz4-11 { width: 100%; padding: 12px; border-radius: 12px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix4-1 { background: #17181d; border-bottom: 1px solid rgba(234,179,8,0.25); overflow: hidden; white-space: nowrap; padding: 8px 0; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im4-1 { margin-right: 60px; }\n  .im4-2 { font-size: 5px; vertical-align: middle; margin-right: 8px; }@keyframes bet420ScrollAnnounce { from { transform: translateX(0); } to { transform: translateX(-100%); } }\n\n  /* ===== bk666-স্টাইল টিকার বার ===== */\n  .bk-ticker {\n    display: flex;\n    align-items: center;\n    height: 38px;\n    background: #1a1a1a;\n    overflow: hidden;\n    /* GPU লেয়ারে প্রোমোট করা — sub-pixel scroll-এর সময় স্ক্রিনশট-২-এর মতো লাইন গ্লিচ আটকায় */\n    transform: translateZ(0);\n    -webkit-transform: translateZ(0);\n    backface-visibility: hidden;\n  }\n  .bk-ticker-bell {\n    flex: 0 0 auto;\n    margin: 0 10px;\n    color: #FFC107;\n    font-size: 15px;\n    display: flex;\n    align-items: center;\n  }\n  .bk-ticker-track {\n    flex: 1 1 auto;\n    min-width: 0;\n    overflow: hidden;\n    white-space: nowrap;\n    transform: translateZ(0);\n  }\n  .bk-ticker-text {\n    display: inline-block;\n    white-space: nowrap;\n    color: #fff;\n    font-size: 12.5px;\n    font-weight: 500;\n    padding-left: 100%;\n    animation: scrollLeft 50s linear infinite;\n    animation-iteration-count: infinite !important;\n    animation-play-state: running !important;\n    will-change: transform;\n  }\n  .bk-ticker-sep { color: #FFC107; }\n  .bk-ticker-app {\n    flex: 0 0 auto;\n    display: flex;\n    align-items: center;\n    gap: 4px;\n    margin: 0 14px 0 12px;\n    padding: 4px 12px;\n    background: #FFD700;\n    color: #000;\n    font-size: 11px;\n    font-weight: 800;\n    border-radius: 12px;\n    text-decoration: none;\n    white-space: nowrap;\n    animation: appBeat 1.6s ease-in-out infinite;\n  }\n  /* নজর কাড়তে: একটু বড়-ছোট হয়, মাঝে হালকা দুলে ওঠে */\n  @keyframes appBeat {\n    0%, 100% { transform: scale(1); }\n    20% { transform: scale(1.13); }\n    40% { transform: scale(.96); }\n    55% { transform: scale(1.1) rotate(-4deg); }\n    65% { transform: scale(1.1) rotate(4deg); }\n    75% { transform: scale(1.06) rotate(-2deg); }\n  }\n  @media (prefers-reduced-motion: reduce) { .bk-ticker-app { animation: none; } }\n  @keyframes scrollLeft {\n    0% { transform: translateX(0); }\n    100% { transform: translateX(-100%); }\n  }\n</style>\n  ";
            }
            out += "\n\n  ";
            if popups.len() > 0 {
            out += "\n    ";
            let p = popups[0].clone(); let p = &p;
            out += "\n    <div class=\"dz4-6\" id=\"bet420AnnouncePopupOverlay\">\n      <div class=\"dz4-7\">\n        <i class=\"fas fa-bullhorn dz4-8\"></i>\n        <h3 class=\"dz4-9\">";
            out += &(esc(&json!((if (ann_lang == "en" && truthy(get(&p, "title_en"))) { text(get(&p, "title_en")) } else { (if truthy(get(&p, "title_bn")) { text(get(&p, "title_bn")) } else { "".to_string() }) }))));
            out += "</h3>\n        <p class=\"dz4-10\">";
            out += &(esc(&json!((if (ann_lang == "en" && truthy(get(&p, "message_en"))) { text(get(&p, "message_en")) } else { text(get(&p, "message_bn")) }))));
            out += "</p>\n        <button data-dismiss-announcement=\"";
            out += &(esc(get(&p, "id")));
            out += "\" data-dismiss-id=\"bet420AnnouncePopupOverlay\" class=\"btn btn-gold dz4-11\">";
            out += &(te("ann_close"));
            out += "</button>\n      </div>\n    </div>\n  ";
            }
            out += "\n\n  <script src=\"/js/views/partials-announcements.js\"></script>\n";
            }
            out += "\n";
            out
        }
        "partials-floating-promo" => {
            let popup_lang = if get(&l, "lang").as_str() == Some("en") { "en" } else { "bn" };
            let popup_images: Vec<String> = (1..=4).map(|n| format!("/images/popups/offer-{n}-{popup_lang}.webp")).collect();
            let popup_words: Value = { let mut m = serde_json::Map::new(); for k in ["taken", "locked", "claim", "wait", "won", "done", "problem", "pick", "egg_taken", "egg_locked", "egg_more"] { m.insert(k.into(), json!(t(&format!("drp_{k}")))); } Value::Object(m) };
            let mut out = String::new();
            if !(truthy(get(&l, "isAgentUser"))) {
            out += "<!-- ভাসমান প্রোমো + প্যানেল + দৈনিক রিওয়ার্ড (গ্লাস মডাল) -->\n";
            out += "\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz2-1 { left: 20px; top: 6px; }\n  .dz2-2 { right: 20px; top: 0px; }\n  .dz2-3 { left: 50%; top: -8px; transform: translateX(-50%); }\n  #lpPromo { position: fixed; right: 12px; bottom: 100px; z-index: 9990; width: 60px; height: 60px; cursor: pointer; animation: lpFloat 3s ease-in-out infinite; }\n  #lpPromo.hide { display: none !important; }\n  @keyframes lpFloat { 0%,100%{transform:translateY(0);} 50%{transform:translateY(-9px);} }\n  #lpPromo .lp-pack { width: 60px; height: 60px; border-radius: 14px; background: radial-gradient(circle at 32% 26%, #ff6b6b, #c81d1d); box-shadow: 0 6px 16px rgba(200,29,29,0.55); display: flex; align-items: center; justify-content: center; font-size: 30px; border: 2px solid rgba(255,255,255,0.3); }\n  #lpPromo .lp-dot { position: absolute; top: -3px; right: -3px; width: 14px; height: 14px; background: #f59e0b; border-radius: 50%; border: 2px solid #111; }\n  #lpPanel { position: fixed; right: 10px; bottom: 90px; z-index: 10005; width: 76px; max-height: 70vh; background: rgba(20,20,20,0.92); box-shadow: 0 8px 28px rgba(0,0,0,0.55); border-radius: 18px; transform: translateX(140%); transition: transform .35s ease; display: flex; flex-direction: column; padding: 48px 0 10px; overflow-y: auto; }\n  #lpPanel.open { transform: translateX(0); }\n  #lpPanel .lp-top { position: absolute; top: 8px; left: 0; right: 0; display: flex; justify-content: space-around; align-items: center; }\n  #lpPanel .lp-top button { width: 30px; height: 30px; border-radius: 50%; border: none; font-size: 15px; color: #fff; cursor: pointer; }\n  #lpPanel .lp-close { background: #6b7280; }\n  #lpPanel .lp-up { background: linear-gradient(135deg,#f97316,#ea580c); }\n  #lpPanel .lp-item { display: flex; flex-direction: column; align-items: center; gap: 3px; text-decoration: none; padding: 7px 4px; background: none; border: none; cursor: pointer; }\n  #lpPanel .lp-icon { width: 46px; height: 46px; border-radius: 12px; display: flex; align-items: center; justify-content: center; font-size: 24px; box-shadow: 0 4px 12px rgba(0,0,0,0.4); }\n  #lpPanel .lp-label { color: #fff; font-size: 9px; font-weight: 600; text-align: center; }\n  .lp-ic-trophy { background: linear-gradient(135deg,#fbbf24,#d97706); }\n  .lp-ic-wheel  { background: linear-gradient(135deg,#dc2626,#7f1d1d); }\n  .lp-ic-egg    { background: linear-gradient(135deg,#a855f7,#6b21a8); }\n  .lp-ic-packet { background: linear-gradient(135deg,#ef4444,#991b1b); }\n\n  /* ===== Popup modal: responsive 320px -> 3200px, WebP-ready image ===== */\n  /* ফ্রেম/ওভারলে/অ্যানিমেশন — মানগুলো অ্যাডমিন সেটিংস থেকে JS দিয়ে CSS ভেরিয়েবলে বসে (/admin/popups) */\n  #lpPopup { position: fixed; inset: 0; background: rgba(0,0,0,var(--pp-overlay, 0.55)); backdrop-filter: blur(var(--pp-blur, 8px)); -webkit-backdrop-filter: blur(var(--pp-blur, 8px)); z-index: 10010; display: none; align-items: var(--pp-align, center); justify-content: center; padding: 22px; }\n  #lpPopup .pp-box { background: var(--pp-bg, linear-gradient(180deg, rgba(10,30,30,.72), rgba(5,10,14,.84))); -webkit-backdrop-filter: blur(24px) saturate(1.6); backdrop-filter: blur(24px) saturate(1.6); border-radius: var(--pp-radius, 26px); border: var(--pp-bw, 1.5px) solid var(--pp-bc, rgba(125,245,220,.55)); box-shadow: 0 24px 70px rgba(0,0,0,.6), 0 0 46px rgba(0,212,154,.28), inset 0 1px 0 rgba(255,255,255,.25); max-width: min(var(--pp-maxw, 480px), 95vw, var(--pp-vhw, 95vw)); width: 100%; max-height: 88vh; position: relative; overflow: hidden; display: flex; flex-direction: column; margin: 0 auto; }\n  @media (prefers-reduced-motion: no-preference) {\n    #lpPopup .pp-box { animation: ppIn .5s cubic-bezier(.2,1.2,.35,1) both; }\n    @keyframes ppIn { from { opacity: 0; transform: translateY(34px) scale(.92); } }\n  }\n  #lpPopup .pp-scroll { overflow-y: auto; flex: 1; }\n  #lpPopup .pp-media { width: 100%; overflow: hidden; }\n  #lpPopup .pp-media.fixed { aspect-ratio: var(--pp-ratio); }\n  #lpPopup .pp-link { display: block; width: 100%; height: 100%; }\n  #lpPopup .pp-img {\n    width: 100%;\n    height: auto;\n    display: block;\n    image-rendering: -webkit-optimize-contrast;\n    image-rendering: crisp-edges;\n  }\n  #lpPopup .pp-media.fixed .pp-img { height: 100%; object-fit: var(--pp-fit, cover); }\n  @keyframes ppFade { from { opacity: 0; } to { opacity: 1; } }\n  @keyframes ppZoom { from { opacity: 0; transform: scale(0.9); } to { opacity: 1; transform: scale(1); } }\n  @keyframes ppSlide { from { opacity: 0; transform: translateX(28px); } to { opacity: 1; transform: translateX(0); } }\n  #lpPopup .pp-anim-fade .pp-media { animation: ppFade 0.35s ease both; }\n  #lpPopup .pp-anim-zoom .pp-media { animation: ppZoom 0.35s ease both; }\n  #lpPopup .pp-anim-slide .pp-media { animation: ppSlide 0.35s ease both; }\n  #lpPopup .pp-caption { padding: 14px 18px 4px; text-align: center; }\n  #lpPopup .pp-caption h2 { font-size: 17px; font-weight: 800; margin: 0 0 5px; color: var(--pp-fg, #fff) !important; -webkit-text-fill-color: var(--pp-fg, #fff) !important; background: none !important; }\n  #lpPopup .pp-caption p { font-size: 13px; margin: 0; color: var(--pp-fg, #c9f2e8) !important; -webkit-text-fill-color: var(--pp-fg, #c9f2e8) !important; line-height: 1.5; }\n\n  /* ===== Cross / close button ===== */\n  #lpPopup button.pp-close, .dr-overlay button.dr-close, .lpFrame-box button.lpFrame-close { position: absolute; top: 12px; right: 12px; width: 36px; height: 36px; min-width: 0 !important; min-height: 0 !important; padding: 0 !important; display: grid; place-items: center; color: #fff !important; background: rgba(6,16,18,.55) !important; -webkit-backdrop-filter: blur(10px); backdrop-filter: blur(10px); border: 1px solid rgba(255,255,255,.4) !important; border-radius: 50%; font-size: 20px; line-height: 1; cursor: pointer; z-index: 6; box-shadow: 0 4px 14px rgba(0,0,0,.35); transition: transform .25s ease; }\n  #lpPopup .pp-close:hover { transform: rotate(90deg); }\n\n  #lpPopup .pp-actions { display: flex; gap: 10px; padding: 12px 14px 14px; }\n  #lpPopup .pp-actions button { flex: 1; padding: 12px; min-height: 48px; border-radius: 14px; font-size: 15px; font-weight: 800; cursor: pointer; }\n  #lpPopup .pp-actions .pp-prev { color: #fff !important; background: rgba(13,26,30,.6) !important; border: 1.5px solid #2fb2f0 !important; }\n  #lpPopup .pp-actions .pp-next, #lpPopup .pp-actions .pp-next * { color: #03181a !important; -webkit-text-fill-color: #03181a !important; }\n  #lpPopup .pp-actions .pp-next { background: linear-gradient(100deg, #00d49a, #2fb2f0) !important; border: 0 !important; box-shadow: 0 6px 18px rgba(0,212,154,.32); }\n  #lpPopup .pp-dots { display: flex; justify-content: center; gap: 6px; padding: 12px 0 2px; }\n  #lpPopup .pp-dots span { width: 7px; height: 7px; border-radius: 7px; background: rgba(255,255,255,.35); transition: width .3s; }\n  #lpPopup .pp-dots span.on { width: 22px; background: linear-gradient(90deg, #00d49a, #2fb2f0); }\n\n  .dr-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.55); backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); z-index: 10020; display: none; align-items: center; justify-content: center; padding: 18px; }\n  .dr-box { position: relative; max-width: 360px; width: 100%; border-radius: 26px; overflow: hidden; border: 1.5px solid rgba(255,216,107,.55); box-shadow: 0 24px 70px rgba(0,0,0,.6), inset 0 1px 0 rgba(255,255,255,.3); -webkit-backdrop-filter: blur(24px) saturate(1.5); backdrop-filter: blur(24px) saturate(1.5); }\n  .dr-red { background: radial-gradient(circle at 50% 0%, rgba(214,31,49,.86), rgba(74,8,18,.88) 75%); padding: 18px 16px 20px; }\n  .dr-egg { background: radial-gradient(circle at 50% 0%, rgba(120,92,18,.84), rgba(20,16,6,.9) 75%); padding: 18px 16px 20px; }\n  .dr-banner-wrap{position:relative;text-align:center;margin-bottom:4px;}\n  .dr-crown{font-size:34px;filter:drop-shadow(0 3px 4px rgba(0,0,0,.4));margin-bottom:-8px;}\n  .dr-banner { background: linear-gradient(180deg,#ff4d4d,#d61f1f); color: #fff; font-weight: 800; font-size: 17px; text-align: center; padding: 9px 0; border-radius: 30px; margin: 0 auto 6px; max-width: 70%; border: 2px solid #ffd06b; }\n  .dr-subtitle { color: #ffe08a; font-size: 13px; text-align: center; font-weight: 700; margin: 8px 6px 12px; line-height: 1.5; }\n  .dr-timer { display: flex; justify-content: center; align-items: center; gap: 6px; margin-bottom: 14px; }\n  .dr-timer .t-label { color: #ffe08a; font-size: 11px; margin-right: 4px; }\n  .dr-timer .t-cell { background: #fff; color: #c81d1d; font-weight: 800; font-size: 18px; border-radius: 7px; padding: 4px 9px; min-width: 36px; text-align: center; }\n  .dr-timer .t-colon { color: #fff; font-weight: 800; }\n  .dr-bigpack { text-align: center; font-size: 110px; line-height: 1; margin: 6px 0 4px; }\n\n  /* সোনার ডিম — লাল স্ট্যান্ডে বসানো ডিম */\n  .dr-eggs { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin: 10px 0 10px; }\n  .dr-egg-item { position: relative; aspect-ratio: 3/4.4; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; cursor: pointer; }\n  .dr-egg-item .egg-glow{ position:absolute; top:2px; left:50%; transform:translateX(-50%); width:60%; height:55%; background:radial-gradient(circle,rgba(255,215,120,.55),rgba(255,215,120,0) 70%); border-radius:50%; }\n  .dr-egg-item .egg-emoji { font-size: 34px; position:relative; z-index:2; filter:drop-shadow(0 3px 3px rgba(0,0,0,.5)); }\n  .dr-egg-item .egg-stand{ width:70%; height:14px; background:linear-gradient(180deg,#c81d1d,#7f1d1d); border-radius:6px 6px 3px 3px; margin-top:-6px; box-shadow:0 3px 6px rgba(0,0,0,.5); position:relative; z-index:1; }\n  .dr-egg-item.opened .egg-emoji { font-size: 22px; opacity: .5; }\n  .dr-egg-item .egg-amt { display: none; font-size: 13px; font-weight: 800; color: #ffd700; margin-top: 2px; }\n  .dr-egg-item.opened .egg-amt { display: block; }\n  .dr-egg-item.win .egg-amt { color: #4ade80; font-size: 15px; }\n\n  /* লাল প্যাকেট — টাকা সহ স্তুপাকার প্যাকেট */\n  .dr-red-stack{ position:relative; width:220px; height:220px; margin:4px auto 10px; }\n  .dr-red-stack .env{ position:absolute; width:150px; height:190px; left:50%; top:50%; border-radius:14px; background:linear-gradient(180deg,#ff6b6b,#c81d1d); border:2px solid #ffd06b; box-shadow:0 8px 18px rgba(0,0,0,.4); }\n  .dr-red-stack .env::after{ content:''; position:absolute; left:50%; top:52%; transform:translate(-50%,-50%); width:38px; height:38px; border-radius:50%; background:radial-gradient(circle at 35% 30%,#ffe9a8,#d4a11a); border:2px solid #fff3cf; }\n  .dr-red-stack .env.e1{ transform:translate(-50%,-50%) rotate(-18deg) translateX(-46px); z-index:1; opacity:.9;}\n  .dr-red-stack .env.e2{ transform:translate(-50%,-50%) rotate(18deg) translateX(46px); z-index:1; opacity:.9;}\n  .dr-red-stack .env.e3{ transform:translate(-50%,-50%); z-index:3; }\n  .dr-red-stack .coin{ position:absolute; width:26px; height:26px; border-radius:50%; background:radial-gradient(circle at 35% 30%,#ffe9a8,#d4a11a); border:2px solid #fff3cf; box-shadow:0 3px 6px rgba(0,0,0,.4); z-index:4; }\n\n  .dr-claim { display: block; width: 86%; margin: 6px auto 4px; padding: 13px; border: none; border-radius: 30px; background: linear-gradient(180deg,#ffd86b,#f0a91e); color: #7a3e00; font-size: 16px; font-weight: 800; cursor: pointer; }\n  .dr-claim:disabled { opacity: .6; }\n  .dr-hint { text-align: center; color: #ffe08a; font-size: 11px; margin-top: 6px; }\n  .dr-success { text-align: center; color: #4ade80; font-size: 16px; font-weight: 800; margin: 8px 0; }\n\n  .lpFrame-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.55); backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); z-index: 10030; display: none; align-items: center; justify-content: center; padding: 14px; }\n  .lpFrame-box { position: relative; width: 100%; max-width: 420px; height: 80vh; background: #14151a; border-radius: 18px; overflow: hidden; box-shadow: 0 12px 40px rgba(0,0,0,0.6); }\n  .lpFrame-box iframe { width: 100%; height: 100%; border: none; }\n</style>\n\n<div id=\"lpPopup\"><div class=\"pp-box\"><button class=\"pp-close\" id=\"lpPopClose\">×</button><div class=\"pp-scroll\"><div id=\"lpPopupBody\"></div><div class=\"pp-dots\" id=\"lpPopupDots\"></div></div><div class=\"pp-actions\"><button class=\"pp-prev\" id=\"lpPopPrev\">";
            out += &(te("previous"));
            out += "</button><button class=\"pp-next\" id=\"lpPopNext\">";
            out += &(te("next"));
            out += "</button></div></div></div>\n\n<div class=\"dr-overlay\" id=\"drRedOverlay\"><div class=\"dr-box dr-red\"><button class=\"dr-close\" id=\"drRedClose\">×</button><div class=\"dr-banner-wrap\"><div class=\"dr-crown\">👑</div><div class=\"dr-banner\">";
            out += &(te("prize"));
            out += "</div></div><div class=\"dr-subtitle\">";
            out += &(te("red_packet_desc"));
            out += "</div><div class=\"dr-timer\"><span class=\"t-label\">";
            out += &(te("time_remaining"));
            out += "</span><span class=\"t-cell\" id=\"drRedH\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drRedM\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drRedS\">00</span></div><div class=\"dr-red-stack\"><div class=\"env e1\"></div><div class=\"env e2\"></div><div class=\"env e3\"></div><div class=\"coin dz2-1\"></div><div class=\"coin dz2-2\"></div><div class=\"coin dz2-3\"></div></div><div id=\"drRedResult\"></div><button class=\"dr-claim\" id=\"drRedBtn\">";
            out += &(te("claim"));
            out += "</button><div class=\"dr-hint\">";
            out += &(te("claim_once_per_day"));
            out += "</div></div></div>\n\n<div class=\"dr-overlay\" id=\"drEggOverlay\"><div class=\"dr-box dr-egg\"><button class=\"dr-close\" id=\"drEggClose\">×</button><div class=\"dr-banner-wrap\"><div class=\"dr-crown\">👑</div><div class=\"dr-banner\">";
            out += &(te("prize"));
            out += "</div></div><div class=\"dr-subtitle\">";
            out += &(te("golden_egg_desc"));
            out += "</div><div class=\"dr-timer\"><span class=\"t-label\">";
            out += &(te("time_remaining"));
            out += "</span><span class=\"t-cell\" id=\"drEggH\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drEggM\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drEggS\">00</span></div><div class=\"dr-eggs\" id=\"drEggGrid\"></div><div id=\"drEggResult\"></div><div class=\"dr-hint\" id=\"drEggHint\">";
            out += &(te("tap_an_egg"));
            out += "</div></div></div>\n\n<div class=\"lpFrame-overlay\" id=\"lpFrameOverlay\"><div class=\"lpFrame-box\"><button class=\"lpFrame-close\" id=\"lpFrameClose\">×</button><iframe id=\"lpFrame\" src=\"about:blank\"></iframe></div></div>\n\n<div id=\"lpPanel\"><div class=\"lp-top\"><button class=\"lp-close\" id=\"lpBtnClose\">×</button><button class=\"lp-up\" id=\"lpBtnUp\">⌃</button></div>\n<button class=\"lp-item\" id=\"lpBtnTour\"><div class=\"lp-icon lp-ic-trophy\">🏆</div><div class=\"lp-label\">";
            out += &(te("tournaments"));
            out += "</div></button>\n<button class=\"lp-item\" id=\"lpBtnWheel\"><div class=\"lp-icon lp-ic-wheel\">🎡</div><div class=\"lp-label\">";
            out += &(te("lucky_spin"));
            out += "</div></button>\n<button class=\"lp-item\" id=\"lpBtnEgg\"><div class=\"lp-icon lp-ic-egg\">🥚</div><div class=\"lp-label\">";
            out += &(te("golden_egg"));
            out += "</div></button>\n<button class=\"lp-item\" id=\"lpBtnRed\"><div class=\"lp-icon lp-ic-packet\">🧧</div><div class=\"lp-label\">";
            out += &(te("red_packet"));
            out += "</div></button></div>\n\n<div id=\"lpPromo\"><div class=\"lp-dot\"></div><div class=\"lp-pack\">🧧</div></div>\n\n<script src=\"/js/vendor/confetti.browser.js\"></script>\n<script type=\"application/json\" id=\"partials-floating-promoConfig\">";
            out += &(json_safe(json!({"images": popup_images, "titles": (1..=4).map(|n| t(&format!("pp_pop_{n}"))).collect::<Vec<_>>(), "words": popup_words, "popup": if truthy(get(&l, "promoPopup")) { get(&l, "promoPopup").clone() } else { Value::Null }})));
            out += "</script>\n<script src=\"/js/views/partials-floating-promo.js?v=";
            out += &(esc(&json!((if truthy(get(&l, "assetVersion")) { text(get(&l, "assetVersion")) } else { "dev".to_string() }))));
            out += "\"></script>\n\n";
            }
            out
        }
        "partials-footer" => {
            let mut out = String::new();
            out += "<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz3-1 { background: var(--bg-surface); border-top: 1px solid var(--border-glass); color: var(--text-muted); padding: 10px 10px 0; margin-top: 12px; }\n  .dz3-2 { max-width: 900px; margin: 0 auto; }\n  .dz3-3 { text-align: center; }\n  .dz3-4 { font-size: 1.3rem; font-weight: 700; margin: 0; }\n  /* লোগো সারি: 18+ বাঁয়ে, লোগো মাঝে, লাইসেন্স ডানে — আলাদা সারির জায়গা বাঁচে */\n  .dz3-logo-row { display: flex; align-items: center; justify-content: center; gap: 10px; margin-bottom: 4px; }\n  .dz3-5 { display: flex; flex-wrap: wrap; gap: 0 4px; justify-content: center; align-items: center; margin-bottom: 6px; line-height: 1.3; }\n  .dz3-6 { display: flex; gap: 8px; justify-content: center; margin-bottom: 8px; }\n  .dz3-7 { padding: 3px 8px; font-size: 9.5px; font-weight: 600; line-height: 1.3; border-radius: 8px; }\n  body footer .footer-18plus { width: 26px; height: 26px; font-size: 9.5px; border-width: 1.5px; flex: 0 0 auto; }\n  .dz3-8 { margin-bottom: 5px; }\n  .dz3-9 { font-size: 10px; font-weight: 700; margin: 0 0 3px; line-height: 1.2; text-align: center; }\n  .dz3-10 { display: grid; grid-template-columns: repeat(6,1fr); gap: 3px; }\n  .dz3-11 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-bottom: 0; }\n  .dz3-12 { font-size: 10px; font-weight: 700; margin: 0 0 3px; line-height: 1.2; }\n  .dz3-13 { display: grid; grid-template-columns: 1fr 1fr; gap: 3px; }\n  .dz3-14 { padding-top: 6px; margin-top: 6px; border-top: 1px solid var(--border-glass); text-align: center; }\n  .dz3-15 { font-size: 10px; color: var(--text-muted); letter-spacing: 0.3px; margin: 0 0 2px; line-height: 1.4; }\n.footer-badge {\n  padding: 3px 2px;\n  border-radius: 6px;\n  text-align: center;\n  font-size: 7px;\n  font-weight: 800;\n  line-height: 1.15;\n  text-transform: uppercase;\n  letter-spacing: 0.2px;\n  min-height: 0;\n  display: flex;\n  flex-direction: row; /* আইকন লেখার পাশে — ব্যাজের উচ্চতা অর্ধেক */\n  align-items: center;\n  justify-content: center;\n  gap: 3px;\n  color: var(--text-main);\n  background: var(--bg-surface-elevated);\n  border: 1px solid var(--border-glass);\n  box-shadow: none;\n  transition: transform 0.2s, box-shadow 0.2s;\n}\n.footer-badge:hover {\n  transform: translateY(-2px);\n  box-shadow: 0 4px 14px rgba(0,0,0,0.25); border-color: var(--secondary);\n}\n.footer-badge i { font-size: 8px; color: var(--gold); }\n.footer-badge-security { color: var(--text-main); }\n.footer-badge-security i { color: #6FB6E8; }\n.footer-badge-responsible { color: var(--text-main); }\n.footer-badge-responsible i { color: var(--secondary); }\n\n.footer-link {\n  color: var(--text-muted);\n  font-size: 11px;\n  font-weight: 600;\n  text-decoration: none;\n  padding: 1px 2px;\n  position: relative;\n  transition: color 0.2s;\n}\n.footer-link:hover, .footer-link:focus {\n  color: var(--secondary);\n}\n.footer-link:not(:last-child)::after {\n  content: \"\";\n  display: inline-block;\n  width: 3px;\n  height: 3px;\n  border-radius: 50%;\n  background: var(--border-glass, rgba(255,255,255,0.2));\n  margin-left: 10px;\n  vertical-align: middle;\n}\n.footer-copyright {\n  margin: 0;\n  font-size: 10px;\n  color: var(--text-muted);\n  letter-spacing: 0.2px;\n}\n\nbody.light-mode .footer-badge {\n  background: #FFFFFF;\n  border: 1px solid var(--border-glass);\n  color: var(--text-main);\n  box-shadow: 0 2px 8px rgba(0,0,0,0.06);\n}\nbody.light-mode .footer-badge i { color: var(--gold); }\nbody.light-mode .footer-badge-security { color: var(--text-main); }\nbody.light-mode .footer-badge-security i { color: #1e78c9; }\nbody.light-mode .footer-badge-responsible { color: var(--text-main); }\nbody.light-mode .footer-badge-responsible i { color: var(--secondary); }\nbody.light-mode .footer-link:hover, body.light-mode .footer-link:focus { color: var(--text-accent); }\n</style>\n\n<footer class=\"dz3-1\">\n  <div class=\"dz3-2\">\n\n    <!-- Brand and Links -->\n    <div class=\"dz3-3\">\n      <div class=\"dz3-logo-row\">\n        <div class=\"footer-18plus\" title=\"18+\">18+</div>\n        <a href=\"/\" class=\"brand-link dz3-4\" aria-label=\"";
            out += &(esc(get(&l, "siteName")));
            out += "\"><picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--footer\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"";
            out += &(esc(get(&l, "siteName")));
            out += "\" decoding=\"async\"></picture></a>\n        <div class=\"footer-license dz3-7\">Curacao Licensed</div>\n      </div>\n      <div class=\"dz3-5\">\n        <a href=\"/privacy\" class=\"footer-link\">";
            out += &(te("privacy_policy"));
            out += "</a>\n        <a href=\"/terms\" class=\"footer-link\">";
            out += &(te("terms_conditions"));
            out += "</a>\n        <a href=\"/rules\" class=\"footer-link\">";
            out += &(te("rules_regulation"));
            out += "</a>\n      </div>\n    </div>\n\n    ";
            out += "\n    ";
            if (l.get("showHomeFeatures").is_some() && truthy(get(&l, "showHomeFeatures"))) {
            out += "\n      ";
            out += &(inc(root, &l, lang, stamp, "home-features", json!({})));
            out += "\n\n    <!-- লাইসেন্স সেকশন -->\n    <div class=\"dz3-8\">\n      <h3 class=\"text-main dz3-9\">";
            out += &(te("footer_license_title"));
            out += "</h3>\n      <div class=\"dz3-10\">\n        <div class=\"footer-badge\"><i class=\"fas fa-shield-alt\"></i>BMM</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-shield-alt\"></i>iTech Labs</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-certificate\"></i>GLI Certified</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-shield-alt\"></i>MGA</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-flask\"></i>Gaming Labs</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-certificate\"></i>PAGCOR</div>\n      </div>\n    </div>\n\n    <div class=\"dz3-11\">\n      <!-- সুরক্ষা করা সেকশন -->\n      <div>\n        <h3 class=\"text-main dz3-12\">";
            out += &(te("footer_security_title"));
            out += "</h3>\n        <div class=\"dz3-13\">\n          <div class=\"footer-badge footer-badge-security\"><i class=\"fas fa-lock\"></i>iovation</div>\n          <div class=\"footer-badge footer-badge-security\"><i class=\"fas fa-user-shield\"></i>ThreatMetrix</div>\n        </div>\n      </div>\n\n      <!-- দায়িত্বশীলভাবে খেলুন সেকশন -->\n      <div>\n        <h3 class=\"text-main dz3-12\">";
            out += &(te("footer_responsible_gaming_title"));
            out += "</h3>\n        <div class=\"dz3-13\">\n          <div class=\"footer-badge footer-badge-responsible\"><i class=\"fas fa-heart\"></i>GamCare</div>\n          <div class=\"footer-badge footer-badge-responsible\"><i class=\"fas fa-hand-paper\"></i>BeGambleAware</div>\n        </div>\n      </div>\n    </div>\n    ";
            }
            out += "\n\n    <!-- Copyright -->\n    <div class=\"dz3-14\">\n      <p class=\"dz3-15\">\n        ";
            out += &(te("responsible_gaming_msg"));
            out += "\n      </p>\n      <p class=\"footer-copyright\">\n        ";
            out += &(te("footer_copyright"));
            out += "\n      </p>\n    </div>\n\n  </div>\n</footer>\n";
            out
        }
        "partials-header" => {
            let mut out = String::new();
            out += "<!-- views/admin/partials/header.ejs -->\n<!-- ব্যবহার: ";
            out += "<%- include('./partials/header', { pageTitle: 'শিরোনাম', pageSubtitle: 'উপ-শিরোনাম' }) %>";
            out += " -->\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .admin-page-title { font-size: 19px; font-weight: 800; color: #fff; line-height: 1.2; }\n  .admin-page-subtitle { font-size: 12px; color: var(--text-muted); margin-top: 2px; }\n\n  .btn {\n    display: inline-flex; align-items: center; gap: 6px; padding: 9px 16px; border-radius: 10px;\n    font-size: 12px; font-weight: 700; border: 1px solid rgba(255,255,255,0.08); cursor: pointer;\n    background: #1c2028; color: #e2e8f0; white-space: nowrap;\n  }\n  .btn-primary { background: #f59e0b; border-color: #f59e0b; color: #14171f; }\n  .btn-green { background: rgba(16,185,129,0.15); border-color: rgba(16,185,129,0.3); color: #10b981; }\n  .btn-red { background: rgba(239,68,68,0.15); border-color: rgba(239,68,68,0.3); color: var(--red-text); }\n  .btn-sm { padding: 6px 12px; font-size: 11px; }\n  .btn:disabled { opacity: 0.5; cursor: not-allowed; }\n\n  .input, .select, textarea.input {\n    width: 100%; background: #14171f; border: 1px solid rgba(255,255,255,0.08); border-radius: 10px;\n    padding: 10px 12px; font-size: 13px; color: #e2e8f0; outline: none;\n  }\n  .input:focus, .select:focus { border-color: #f59e0b; }\n  .input-icon-wrap { position: relative; }\n  .input-icon-wrap i { position: absolute; left: 12px; top: 50%; transform: translateY(-50%); color: var(--text-muted); font-size: 12px; }\n  .input-icon-wrap .input { padding-left: 32px; }\n\n  .modal-overlay {\n    position: fixed; inset: 0; background: rgba(0,0,0,0.65); z-index: 100; display: none;\n    align-items: center; justify-content: center; padding: 16px;\n  }\n  .modal-overlay.show { display: flex; }\n  .modal-box {\n    background: #171b23; border: 1px solid rgba(255,255,255,0.08); border-radius: 16px;\n    width: 100%; max-width: 420px; max-height: 85vh; overflow-y: auto;\n  }\n  .modal-header { padding: 16px; border-bottom: 1px solid rgba(255,255,255,0.06); display: flex; align-items: center; justify-content: space-between; }\n  .modal-header h3 { font-size: 14px; font-weight: 800; color: #fff; }\n  .modal-close { background: none; border: none; color: var(--text-muted); font-size: 16px; cursor: pointer; }\n  .modal-body { padding: 16px; }\n  .modal-footer { padding: 12px 16px; border-top: 1px solid rgba(255,255,255,0.06); display: flex; gap: 8px; justify-content: flex-end; }\n\n  .empty-state { padding: 40px 16px; text-align: center; color: var(--text-muted); font-size: 13px; }\n  .toast {\n    position: fixed; bottom: 16px; left: 50%; transform: translateX(-50%); background: #171b23;\n    border: 1px solid rgba(255,255,255,0.1); color: #fff; padding: 10px 18px; border-radius: 10px;\n    font-size: 12px; z-index: 200; display: none; box-shadow: 0 8px 24px rgba(0,0,0,0.4);\n  }\n  .toast.show { display: block; }\n</style>\n\n<div class=\"admin-topbar\">\n  <button class=\"admin-hamburger\" data-admin-sidebar=\"toggle\"><i class=\"fas fa-bars\"></i></button>\n  <div>\n    <div class=\"admin-page-title\">";
            out += &(esc(&json!((if l.get("pageTitle").is_some() { text(get(&l, "pageTitle")) } else { t("adm_page_title_fallback") }))));
            out += "</div>\n    ";
            if (l.get("pageSubtitle").is_some() && truthy(get(&l, "pageSubtitle"))) {
            out += "\n      <div class=\"admin-page-subtitle\">";
            out += &(esc(get(&l, "pageSubtitle")));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n</div>\n\n<div class=\"toast\" id=\"adminToast\"></div>\n\n<script src=\"/js/views/partials-header.js\"></script>\n";
            out
        }
        "partials-sidebar" => {
            let mut out = String::new();
            out += "<!-- views/partials/sidebar.ejs -->\n<aside class=\"w-64 bg-slate-900 border-r border-slate-700 flex flex-col h-screen sticky top-0\">\n    <!-- Logo -->\n    <div class=\"px-6 py-6 border-b border-slate-700\">\n        <div class=\"flex items-center gap-3\">\n            <link rel=\"stylesheet\" href=\"/css/brand.css?v=";
            out += &(esc(&json!((if truthy(get(&l, "assetVersion")) { text(get(&l, "assetVersion")) } else { "dev".to_string() }))));
            out += "\">\n            <div>\n                <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--admin\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"Bet420\" decoding=\"async\"></picture>\n                <p class=\"text-[10px] text-slate-400 mt-1\">Admin Panel</p>\n            </div>\n        </div>\n    </div>\n\n    <!-- Navigation -->\n    <nav class=\"flex-1 px-3 py-4 overflow-y-auto\">\n        <div class=\"space-y-1\">\n            <!-- Dashboard -->\n            <a href=\"/admin/dashboard\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("dashboard")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-tachometer-alt w-5\"></i>\n                <span>Dashboard</span>\n            </a>\n\n            <!-- Users -->\n            <a href=\"/admin/users\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("users")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-users w-5\"></i>\n                <span>Users</span>\n            </a>\n\n\n            <!-- Bets -->\n            <a href=\"/admin/bets\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("bets")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-ticket-alt w-5\"></i>\n                <span>Bets</span>\n            </a>\n\n            <!-- Matches -->\n            <a href=\"/admin/matches\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("matches")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-gamepad w-5\"></i>\n                <span>Matches</span>\n            </a>\n\n            <!-- Markets -->\n            <a href=\"/admin/markets\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("markets")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-chart-line w-5\"></i>\n                <span>Markets</span>\n            </a>\n\n            <!-- Bonuses -->\n            <a href=\"/admin/bonuses\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("bonuses")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-gift w-5\"></i>\n                <span>Bonuses</span>\n            </a>\n\n            <!-- Promotions -->\n            <a href=\"/admin/promotions\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("promotions")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-tags w-5\"></i>\n                <span>Promotions</span>\n            </a>\n\n            <!-- Reports -->\n            <a href=\"/admin/reports\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("reports")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-file-alt w-5\"></i>\n                <span>Reports</span>\n            </a>\n\n            <!-- News -->\n            <a href=\"/admin/news\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("news")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-newspaper w-5\"></i>\n                <span>News</span>\n            </a>\n\n            <!-- Tournaments -->\n            <a href=\"/admin/tournaments\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("tournaments")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-trophy w-5\"></i>\n                <span>Tournaments</span>\n            </a>\n\n            <!-- Chat -->\n            <a href=\"/admin/chat\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("chat")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-comments w-5\"></i>\n                <span>Live Chat</span>\n            </a>\n\n            <!-- Activity Log -->\n            <a href=\"/admin/activity\" \n               class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("activity")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n                <i class=\"fas fa-history w-5\"></i>\n                <span>Activity Log</span>\n            </a>\n        </div>\n    </nav>\n\n    <!-- Bottom Section -->\n    <div class=\"p-4 border-t border-slate-700\">\n        <!-- Settings -->\n        <a href=\"/admin/settings\" \n           class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium transition-all mb-2 ";
            out += &(esc(&json!((if (l.get("activePage").is_some() && get(&l, "activePage").as_str() == Some("settings")) { "bg-blue-600 text-white".to_string() } else { "text-slate-300 hover:bg-slate-800 hover:text-white".to_string() }))));
            out += "\">\n            <i class=\"fas fa-cog w-5\"></i>\n            <span>Settings</span>\n        </a>\n\n        <!-- Logout -->\n        <a href=\"/admin/logout\" \n           class=\"flex items-center gap-3 px-4 py-3 rounded-2xl text-sm font-medium text-red-400 hover:bg-red-500/10 hover:text-red-400 transition-all\">\n            <i class=\"fas fa-sign-out-alt w-5\"></i>\n            <span>Logout</span>\n        </a>\n    </div>\n</aside>\n";
            out
        }
        "partials-tournament-showcase" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let tshow_leaders: Vec<Value> = vec![
                json!({"initial": "R", "nick": "rakib_h", "bets": 48, "points": 3820, "prize": 25000}),
                json!({"initial": "S", "nick": "sumaiya_a", "bets": 39, "points": 3150, "prize": 15000}),
                json!({"initial": "T", "nick": "tanvir_i", "bets": 52, "points": 2940, "prize": 10000}),
                json!({"initial": "N", "nick": "nadia_r", "bets": 31, "points": 2110, "prize": null}),
                json!({"initial": "F", "nick": "fahim_c", "bets": 27, "points": 1870, "prize": null}),
            ];
            let tshow_me = json!({"initial": if truthy(get(get(&l, "user"), "username")) { text(get(get(&l, "user"), "username")).chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_else(|| "?".into()) } else { "?".to_string() }, "bets": 22, "points": 1240, "rank": 7});
            let tshow_winners: Vec<Value> = vec![
                json!({"initial": "S", "nick": "shakil_a", "tour": t("tshow_sample_tour_football"), "prize": 18000}),
                json!({"initial": "M", "nick": "mitu_b", "tour": t("tshow_sample_tour_t20"), "prize": 12500}),
                json!({"initial": "A", "nick": "ariful_h", "tour": t("tshow_sample_tour_cricket"), "prize": 9000}),
                json!({"initial": "S", "nick": "sadia_n", "tour": t("tshow_sample_tour_football"), "prize": 7200}),
            ];
            let mut out = String::new();
            out += "<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .qq2-1 { width: 62%; }\n  .qq2-2 { width: 50%; }\n  .qq2-3 { width: 30%; }\n  .qq2-4 { width: 20%; }\n  .qq2-5 { background: var(--gold); }\n  .qq2-6 { background: var(--primary); }\n  .qq2-7 { background: var(--secondary); }\n</style>\n";
            out += "\n\n<section class=\"tshow\" aria-label=\"";
            out += &(te("tshow_aria"));
            out += "\">\n\n  <span class=\"tshow-ribbon\"><i class=\"fas fa-eye\"></i> ";
            out += &(te("tshow_preview_badge"));
            out += "</span>\n\n  <div class=\"tshow-grid\">\n\n    <div>\n      <!-- হেডার: সময়ের রেল + নিজের অবস্থান -->\n      <div class=\"tshow-hero\">\n        <div class=\"tshow-rail\">\n          <div class=\"tshow-rail-track\"><div class=\"tshow-rail-fill qq2-1\"></div></div>\n          <div class=\"tshow-rail-text\">";
            out += &(te("tshow_ends_in"));
            out += " <b>";
            out += &(te("tshow_sample_remaining"));
            out += "</b></div>\n        </div>\n\n        <div class=\"tshow-eyebrow\">";
            out += &(te("tshow_running"));
            out += "</div>\n        <div class=\"tshow-name\">";
            out += &(te("tshow_sample_tour_cricket"));
            out += "</div>\n\n        <div class=\"tshow-standing\">\n          <div class=\"tshow-pos\">\n            <span class=\"big\">";
            out += &(esc(&json!(locale_num(Some(get(&tshow_me, "rank")), en))));
            out += "</span><span class=\"of\">/";
            out += &(esc(&json!(locale_num(Some(&json!(142)), en))));
            out += "</span>\n          </div>\n          <div class=\"tshow-standing-meta\">\n            <span class=\"tshow-delta\"><i class=\"fas fa-arrow-up\"></i> ";
            out += &(te("tshow_moved_up"));
            out += "</span>\n            <div class=\"tshow-mypoints\">";
            out += &(te("tshow_your_points"));
            out += " <b>";
            out += &(esc(&json!(locale_num(Some(get(&tshow_me, "points")), en))));
            out += "</b></div>\n          </div>\n        </div>\n      </div>\n\n      <!-- প্রাইজ পুল ও তার ভাগ -->\n      <div class=\"tshow-pool\">\n        <div class=\"tshow-pool-top\">\n          <span class=\"tshow-pool-cur\">৳</span>\n          <span class=\"tshow-pool-amount\">";
            out += &(esc(&json!(locale_num(Some(&json!(50000)), en))));
            out += "</span>\n          <span class=\"tshow-pool-side\">";
            out += &(esc(&json!(locale_num(Some(&json!(142)), en))));
            out += " ";
            out += &(te("tshow_participants"));
            out += "</span>\n        </div>\n\n        <div class=\"tshow-split\">\n          <i class=\"p1 qq2-2\"></i><i class=\"p2 qq2-3\"></i><i class=\"p3 qq2-4\"></i>\n        </div>\n\n        <div class=\"tshow-key\">\n          <div><span class=\"amt\">৳";
            out += &(esc(&json!(locale_num(Some(&json!(25000)), en))));
            out += "</span><span class=\"sw qq2-5\"></span>";
            out += &(te("tshow_first"));
            out += "</div>\n          <div><span class=\"amt\">৳";
            out += &(esc(&json!(locale_num(Some(&json!(15000)), en))));
            out += "</span><span class=\"sw qq2-6\"></span>";
            out += &(te("tshow_second"));
            out += "</div>\n          <div><span class=\"amt\">৳";
            out += &(esc(&json!(locale_num(Some(&json!(10000)), en))));
            out += "</span><span class=\"sw qq2-7\"></span>";
            out += &(te("tshow_third"));
            out += "</div>\n        </div>\n      </div>\n    </div>\n\n    <!-- লিডারবোর্ড -->\n    <div class=\"tshow-board\">\n      ";
            for (i, row) in tshow_leaders.clone().into_iter().enumerate() { let row = &row;
            out += "\n        ";
            if (i as f64) == 3.0 {
            out += "\n          <div class=\"tshow-cut\"><span>";
            out += &(te("tshow_payout_line"));
            out += "</span><i></i></div>\n        ";
            }
            out += "\n        <div class=\"tshow-row ";
            out += &(esc(&json!((if truthy(get(row, "prize")) { "is-paid".to_string() } else { "".to_string() }))));
            out += "\">\n          <div class=\"tshow-rank\">";
            out += &(esc(&json!(locale_num(Some(&json!((i + 1) as f64)), en))));
            out += "</div>\n          <div class=\"tshow-who\">\n            <div class=\"tshow-av\">";
            out += &(esc(get(row, "initial")));
            out += "</div>\n            <div>\n              <div class=\"tshow-nick\">";
            out += &(esc(get(row, "nick")));
            out += "</div>\n              <div class=\"tshow-sub\">";
            out += &(esc(get(row, "bets")));
            out += " ";
            out += &(te("tshow_bets"));
            out += "</div>\n            </div>\n          </div>\n          <div class=\"tshow-score\">\n            <div class=\"pts\">";
            out += &(esc(&json!(locale_num(Some(get(row, "points")), en))));
            out += "</div>\n            ";
            if truthy(get(row, "prize")) {
            out += "\n              <div class=\"prize\">৳";
            out += &(esc(&json!(locale_num(Some(get(row, "prize")), en))));
            out += "</div>\n            ";
            } else {
            out += "\n              <div class=\"prize blank\">—</div>\n            ";
            }
            out += "\n          </div>\n        </div>\n      ";
            }
            out += "\n\n      <div class=\"tshow-row is-me\">\n        <div class=\"tshow-rank\">";
            out += &(esc(&json!(locale_num(Some(get(&tshow_me, "rank")), en))));
            out += "</div>\n        <div class=\"tshow-who\">\n          <div class=\"tshow-av\">";
            out += &(esc(get(&tshow_me, "initial")));
            out += "</div>\n          <div>\n            <div class=\"tshow-nick\">";
            out += &(te("tshow_you"));
            out += "</div>\n            <div class=\"tshow-sub\">";
            out += &(esc(get(&tshow_me, "bets")));
            out += " ";
            out += &(te("tshow_bets"));
            out += "</div>\n          </div>\n        </div>\n        <div class=\"tshow-score\">\n          <div class=\"pts\">";
            out += &(esc(&json!(locale_num(Some(get(&tshow_me, "points")), en))));
            out += "</div>\n          <div class=\"prize blank\">—</div>\n        </div>\n      </div>\n    </div>\n\n  </div>\n\n  <!-- সাম্প্রতিক বিজয়ী -->\n  <div class=\"tshow-winners\">\n    ";
            for w in tshow_winners { let w = &w;
            out += "\n      <div class=\"tshow-winner\">\n        <div class=\"tshow-av\">";
            out += &(esc(get(w, "initial")));
            out += "</div>\n        <div class=\"tshow-winner-name\">";
            out += &(esc(get(w, "nick")));
            out += "</div>\n        <div class=\"tshow-winner-tour\">";
            out += &(esc(get(w, "tour")));
            out += "</div>\n        <div class=\"tshow-winner-prize\"><span class=\"cur\">৳</span>";
            out += &(esc(&json!(locale_num(Some(get(w, "prize")), en))));
            out += "</div>\n      </div>\n    ";
            }
            out += "\n  </div>\n\n  <!-- নিয়ম -->\n  <div class=\"tshow-rules\">\n    <details class=\"tshow-rule\" open>\n      <summary>";
            out += &(te("tshow_rule_points_q"));
            out += "</summary>\n      <p>";
            out += &(te("tshow_rule_points_a"));
            out += "</p>\n    </details>\n    <details class=\"tshow-rule\">\n      <summary>";
            out += &(te("tshow_rule_payout_q"));
            out += "</summary>\n      <p>";
            out += &(te("tshow_rule_payout_a"));
            out += "</p>\n    </details>\n    <details class=\"tshow-rule\">\n      <summary>";
            out += &(te("tshow_rule_tie_q"));
            out += "</summary>\n      <p>";
            out += &(te("tshow_rule_tie_a"));
            out += "</p>\n    </details>\n    <details class=\"tshow-rule\">\n      <summary>";
            out += &(te("tshow_rule_cancel_q"));
            out += "</summary>\n      <p>";
            out += &(te("tshow_rule_cancel_a"));
            out += "</p>\n    </details>\n  </div>\n\n</section>\n";
            out
        }
        "profile-share" => {
            let share_url = format!("{}{}", text(get(&l, "baseUrl")), if truthy(get(&l, "user")) && truthy(get(get(&l, "user"), "referral_code")) { format!("/register?ref={}", text(get(get(&l, "user"), "referral_code"))) } else { "/".to_string() });
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz61-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz61-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz61-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz61-4 { background: var(--grad-primary); border-radius: 16px; padding: 24px; margin-bottom: 16px; text-align: center; }\n  .dz61-5 { color: #fff; font-size: 16px; font-weight: bold; }\n  .dz61-6 { color: rgba(255,255,255,0.9); font-size: 13px; margin-top: 4px; }\n  .dz61-7 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 20px; margin-bottom: 16px; }\n  .dz61-8 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz61-9 { background: #25D366; color: #0B3B1E; text-decoration: none; text-align: center; padding: 12px; border-radius: 10px; font-weight: bold; font-size: 13px; }\n  .dz61-10 { background: #1773E9; color: #fff; text-decoration: none; text-align: center; padding: 12px; border-radius: 10px; font-weight: bold; font-size: 13px; }\n  .dz61-11 { background: #007DBC; color: #fff; text-decoration: none; text-align: center; padding: 12px; border-radius: 10px; font-weight: bold; font-size: 13px; }\n  .dz61-12 { background: #475569; color: #fff; border: none; text-align: center; padding: 12px; border-radius: 10px; font-weight: bold; font-size: 13px; cursor: pointer; }\n  .dz61-13 { width: 100%; background: var(--bg-surface-elevated); border: 1px solid var(--border-glass); color: var(--text-muted); padding: 10px; border-radius: 8px; margin-top: 12px; font-size: 12px; }\n  .dz61-14 { background: rgba(245,158,11,0.1); border: 1px solid var(--gold,#f59e0b); border-radius: 16px; padding: 20px; text-align: center; }\n  .dz61-15 { color: #10b981; font-size: 14px; font-weight: bold; }\n  .dz61-16 { color: var(--text-muted); font-size: 12px; margin-top: 4px; }\n  .dz61-17 { color: var(--text-main); font-size: 13px; margin-bottom: 12px; }\n  .dz61-18 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im62-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im62-2 { font-size: 44px; margin-bottom: 6px; }\n  .im62-3 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }\n  .im62-4 { margin: 0; }\n  .im62-5 { width: 100%; justify-content: center; font-weight: 700; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container dz61-1\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  ";
            if (l.get("loadError").is_some() && truthy(get(&l, "loadError"))) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(te("common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im62-1\">\n    <a class=\"dz61-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz61-3\">📤 ";
            out += &(te("shr_title"));
            out += "</h1>\n  </div>\n\n  <div class=\"dz61-4\">\n    <div class=\"im62-2\">📤</div>\n    <div class=\"dz61-5\">";
            out += &(te("shr_heading"));
            out += "</div>\n    <div class=\"dz61-6\">\n      ";
            out += &(te("share_daily_pre"));
            out += " ";
            out += &(te("prof_share"));
            out += " ";
            out += &(te("share_daily_post"));
            out += " <strong>";
            out += &(esc(&json!((if truthy(get(&l, "share")) { text(get(get(&l, "share"), "bonus")) } else { "20".to_string() }))));
            out += " ";
            out += &(te("taka"));
            out += "</strong>";
            out += &(te("share_daily_tail"));
            out += "\n    </div>\n  </div>\n\n  ";
            out += "\n\n  <!-- শেয়ার বাটন -->\n  <div class=\"dz61-7\">\n    <div class=\"dz61-8\">";
            out += &(te("shr_where"));
            out += "</div>\n    <div class=\"im62-3\">\n      <a class=\"dz61-9\" href=\"https://wa.me/?text=";
            out += &(esc(&json!(encode_uri(&format!("{}{}", t("shr_message"), format!("{}{}", " ".to_string(), share_url.clone()))))));
            out += "\" target=\"_blank\">\n        WhatsApp\n      </a>\n      <a class=\"dz61-10\" href=\"https://www.facebook.com/sharer/sharer.php?u=";
            out += &(esc(&json!(encode_uri(&share_url.clone()))));
            out += "\" target=\"_blank\">\n        Facebook\n      </a>\n      <a class=\"dz61-11\" href=\"https://t.me/share/url?url=";
            out += &(esc(&json!(encode_uri(&share_url.clone()))));
            out += "&text=";
            out += &(esc(&json!(encode_uri(&t("shr_message")))));
            out += "\" target=\"_blank\">\n        Telegram\n      </a>\n      <button class=\"dz61-12\" data-copy-link>\n        ";
            out += &(te("shr_copy_link"));
            out += "\n      </button>\n    </div>\n    <input class=\"dz61-13\" type=\"text\" id=\"shareLink\" value=\"";
            out += &(esc(&json!(share_url.clone())));
            out += "\" readonly>\n  </div>\n\n  <!-- বোনাস ক্লেইম -->\n  <div class=\"dz61-14\">\n    ";
            if (truthy(get(&l, "share")) && truthy(get(get(&l, "share"), "claimed"))) {
            out += "\n      <div class=\"dz61-15\">✅ ";
            out += &(te("shr_claimed"));
            out += "</div>\n      <div class=\"dz61-16\">";
            out += &(te("shr_come_back"));
            out += "</div>\n    ";
            } else {
            out += "\n      <div class=\"dz61-17\">";
            out += &(te("shr_after_share"));
            out += "</div>\n      <form class=\"im62-4\" action=\"/profile/share/claim\" method=\"POST\">\n        <button type=\"submit\" class=\"btn btn-primary im62-5\">\n          🎁 ";
            out += &(te("prof_share"));
            out += " ";
            out += &(te("share_claim_bonus"));
            out += " (";
            out += &(esc(&json!((if truthy(get(&l, "share")) { text(get(get(&l, "share"), "bonus")) } else { "20".to_string() }))));
            out += " ";
            out += &(te("taka"));
            out += ")\n        </button>\n      </form>\n    ";
            }
            out += "\n  </div>\n\n  <p class=\"dz61-18\">\n    ";
            out += &(te("shr_footer"));
            out += "\n  </p>\n\n</div>\n\n<script src=\"/js/views/profile-share.js\"></script>\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "profile-streak" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let streak = get(&l, "streak").clone(); let streak = &streak;
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz66-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz66-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz66-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz66-4 { background: linear-gradient(135deg,#f97316,#ef4444); border-radius: 16px; padding: 24px; margin-bottom: 16px; text-align: center; }\n  .dz66-5 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz66-6 { color: var(--text-main); font-size: 38px; font-weight: 900; }\n  .dz66-7 { color: rgba(255,255,255,0.9); font-size: 12px; margin-top: 4px; }\n  .dz66-8 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; margin-bottom: 16px; text-align: center; }\n  .dz66-9 { color: var(--text-muted); font-size: 13px; }\n  .dz66-10 { color: #f59e0b; font-size: 16px; font-weight: bold; margin-top: 4px; }\n  .dz66-11 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; }\n  .dz66-12 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz66-13 { color: #f59e0b; font-size: 13px; font-weight: bold; }\n  .dz66-14 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; margin-top: 16px; }\n  .dz66-15 { display: flex; justify-content: space-between; padding: 8px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz66-16 { color: var(--text-main); font-size: 13px; }\n  .dz66-17 { color: var(--text-muted); font-size: 11px; }\n  .dz66-18 { color: #10b981; font-size: 13px; font-weight: bold; }\n  .dz66-19 { color: var(--text-muted); font-size: 13px; text-align: center; padding: 10px; }\n  .dz66-20 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  .dz66-21 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im67-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im67-2 { font-size: 44px; margin-bottom: 4px; }\n  .rwd-pending { background: rgba(16,185,129,0.1); border: 1px solid #10b981; border-radius: 14px; padding: 14px; margin-bottom: 16px; }\n  .rwd-pending-title { color: var(--text-main); font-size: 14px; font-weight: bold; margin-bottom: 10px; }\n  .rwd-pending-row { display: flex; justify-content: space-between; align-items: center; padding: 8px 0; }\n  .rwd-pending-label { color: var(--text-main); font-size: 13px; }\n  .rwd-claim-form { margin: 0; }\n  .rwd-claim-btn { background: var(--grad-primary); color: var(--text-white); border: 0; border-radius: 999px; padding: 6px 16px; font-size: 12px; font-weight: 700; cursor: pointer; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container dz66-1\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  ";
            if l.get("loadError").is_some() && truthy(get(&l, "loadError")) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(te("common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im67-1\">\n    <a class=\"dz66-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz66-3\">🔥 ";
            out += &(te("stk_title"));
            out += "</h1>\n  </div>\n\n  ";
            if truthy(streak) {
            out += "\n    <!-- বর্তমান স্ট্রিক -->\n    <div class=\"dz66-4\">\n      <div class=\"im67-2\">🔥</div>\n      <div class=\"dz66-5\">";
            out += &(te("stk_current"));
            out += "</div>\n      <div class=\"dz66-6\">";
            out += &(esc(get(streak, "current")));
            out += "</div>\n      <div class=\"dz66-7\">";
            out += &(esc(&json!(js_replace(&t("stk_best"), "{value}", &text(get(streak, "best"))))));
            out += "</div>\n    </div>\n\n    <!-- পরের মাইলস্টোন -->\n    ";
            if truthy(get(streak, "pending")) && get(streak, "pending").as_array().map_or(0, |a| a.len()) > 0 {
            out += "\n      <div class=\"rwd-pending\">\n        <div class=\"rwd-pending-title\">🎁 ";
            out += &(te("stk_pending_title"));
            out += "</div>\n        ";
            for p in get(streak, "pending").as_array().cloned().unwrap_or_default() { let p = &p;
            out += "\n          <div class=\"rwd-pending-row\">\n            <div class=\"rwd-pending-label\">";
            out += &(esc(&json!(js_replace(&t("stk_wins_in_row"), "{n}", &text(get(p, "streak"))))));
            out += " — ";
            out += &(esc(get(p, "amount")));
            out += " ";
            out += &(te("taka"));
            out += "</div>\n            <form method=\"POST\" action=\"/profile/streak/claim/";
            out += &(esc(get(p, "id")));
            out += "\" class=\"rwd-claim-form\">\n              <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n              <button type=\"submit\" class=\"rwd-claim-btn\">";
            out += &(te("claim"));
            out += "</button>\n            </form>\n          </div>\n        ";
            }
            out += "\n      </div>\n    ";
            }
            out += "\n\n    ";
            if truthy(get(streak, "nextMilestone")) {
            out += "\n      <div class=\"dz66-8\">\n        <div class=\"dz66-9\">";
            out += &(te("stk_next_needed"));
            out += "</div>\n        <div class=\"dz66-10\">\n          ";
            out += &(esc(&json!(js_replace(&js_replace(&t("stk_next_detail"), "{n}", &num_str(js_num(Some(get(streak, "nextMilestone"))) - js_num(Some(get(streak, "current"))))), "{mult}", &text(get(streak, "nextMultiplier"))))));
            out += "\n        </div>\n      </div>\n    ";
            }
            out += "\n\n    <!-- সব মাইলস্টোন -->\n    <div class=\"dz66-11\">\n      <div class=\"dz66-12\">🎯 ";
            out += &(te("stk_milestones"));
            out += "</div>\n      ";
            for m in get(streak, "milestones").as_array().cloned().unwrap_or_default() { let m = &m; let reached = js_num(Some(get(streak, "current"))) >= js_num(Some(get(m, "streak")));
            out += "\n        <div style=\"display:flex;justify-content:space-between;align-items:center;padding:12px;margin-bottom:8px;border-radius:10px;background:";
            out += &(esc(&json!(if reached { "rgba(16,185,129,0.12)" } else { "rgba(255,255,255,0.03)" })));
            out += ";border:1px solid ";
            out += &(esc(&json!(if reached { "#10b981" } else { "transparent" })));
            out += ";\">\n          <div style=\"color:";
            out += &(esc(&json!(if reached { "var(--text-main)" } else { "var(--text-muted)" })));
            out += ";font-size:14px;font-weight:bold;\">\n            ";
            out += &(esc(&json!(if reached { "✅" } else { "🔒" })));
            out += " ";
            out += &(esc(&json!(js_replace(&t("stk_wins_in_row"), "{n}", &text(get(m, "streak"))))));
            out += "\n          </div>\n          ";
            if reached {
            out += "\n            <div class=\"dz66-13\">";
            out += &(esc(get(m, "multiplier")));
            out += "x 🪙</div>\n          ";
            } else {
            out += "\n            <!-- লক করা মাইলস্টোনে গুণক (multiplier) না দেখিয়ে শুধু \"Claim\" দেখানো হচ্ছে।\n                 মাইলস্টোনে পৌঁছালে বোনাস জমা হয়, ওপরের \"ক্লেম করার বোনাস\" অংশ থেকে ইউজার\n                 নিজে ক্লেম করে (services/streak.js claimStreakBonus)। এই বাটন শুধু ইঙ্গিত। -->\n            <button type=\"button\" disabled style=\"background:rgba(255,255,255,0.06);color:var(--text-muted);border:1px solid rgba(255,255,255,0.12);border-radius:999px;padding:5px 14px;font-size:12px;font-weight:700;cursor:not-allowed;\">\n              ";
            out += &(te("claim"));
            out += "\n            </button>\n          ";
            }
            out += "\n        </div>\n      ";
            }
            out += "\n    </div>\n\n    <!-- স্ট্রিক হিস্ট্রি -->\n    <div class=\"dz66-14\">\n      <div class=\"dz66-12\">🧾 ";
            out += &(te("stk_history"));
            out += "</div>\n      ";
            if truthy(get(streak, "history")) && get(streak, "history").as_array().map_or(0, |a| a.len()) > 0 {
            out += "\n        ";
            for h in get(streak, "history").as_array().cloned().unwrap_or_default() { let h = &h;
            out += "\n          <div class=\"dz66-15\">\n            <div>\n              <div class=\"dz66-16\">";
            out += &(esc(get(h, "description")));
            out += "</div>\n              <div class=\"dz66-17\">";
            out += &(esc(&json!(locale_day(Some(get(h, "created_at")), en))));
            out += "</div>\n            </div>\n            <div class=\"dz66-18\">+";
            out += &(esc(get(h, "amount")));
            out += "</div>\n          </div>\n        ";
            }
            out += "\n      ";
            } else {
            out += "\n        <div class=\"dz66-19\">";
            out += &(te("stk_no_history"));
            out += "</div>\n      ";
            }
            out += "\n    </div>\n\n    <p class=\"dz66-20\">\n      ";
            out += &(te("stk_info_1"));
            out += "<br>\n      ";
            out += &(te("stk_info_2"));
            out += "\n    </p>\n\n  ";
            } else {
            out += "\n    <div class=\"dz66-21\">\n      ";
            out += &(te("stk_load_error"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "profile-wheel" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let status = get(&l, "status").clone(); let status = &status;
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz69-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; text-align: center; }\n  .dz69-2 { display: flex; align-items: center; gap: 12px; margin-bottom: 6px; }\n  .dz69-3 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz69-4 { color: var(--text-muted); font-size: 13px; margin-bottom: 6px; }\n  .dz69-5 { color: #f59e0b; font-size: 13px; font-weight: bold; margin-bottom: 20px; }\n  .dz69-6 { background: rgba(255,255,255,0.05); border-radius: 12px; padding: 16px; color: var(--text-muted); font-size: 14px; }\n  .dz69-7 { color: #f59e0b; }\n  .dz69-8 { margin-top: 20px; font-size: 18px; font-weight: bold; color: #10b981; }\n  .dz69-9 { margin-top: 30px; text-align: left; }\n  .dz69-10 { color: var(--text-main); font-size: 15px; font-weight: bold; margin-bottom: 10px; }\n  .dz69-11 { display: flex; justify-content: space-between; background: rgba(255,255,255,0.05); border-radius: 10px; padding: 10px 14px; margin-bottom: 8px; }\n  .dz69-12 { color: var(--text-muted); font-size: 13px; }\n  .dz69-13 { color: #f59e0b; font-size: 13px; font-weight: bold; }\n  .dz69-14 { color: var(--text-muted); font-size: 13px; text-align: center; padding: 16px; }\n  .fa-crown-banner{position:relative;text-align:center;margin:6px auto 18px;max-width:340px;}\n  .fa-crown-banner .crown{font-size:38px;filter:drop-shadow(0 3px 4px rgba(0,0,0,.4));}\n  .fa-crown-banner .ribbon{background:linear-gradient(180deg,#ff6b6b,#d61f1f);color:#fff;font-weight:800;font-size:18px;padding:8px 0;border-radius:30px;margin-top:-10px;border:2px solid #ffd06b;box-shadow:0 4px 10px rgba(0,0,0,.35);}\n  .fa-wheel-wrap{position:relative;width:300px;height:300px;margin:0 auto 20px;}\n  .fa-wheel-ring{position:absolute;inset:0;border-radius:50%;background:radial-gradient(circle at 50% 50%,#ffdf8a 0%,#f0a91e 60%,#c9791a 100%);box-shadow:0 0 40px rgba(245,158,11,.5), inset 0 0 0 6px rgba(255,255,255,.25);}\n  .fa-wheel-ring::before{content:'';position:absolute;inset:6px;border-radius:50%;background:repeating-conic-gradient(#fff9e8 0deg 4deg, transparent 4deg 12deg);opacity:.35;}\n  .fa-bulb{position:absolute;width:8px;height:8px;border-radius:50%;background:#fff8d6;box-shadow:0 0 6px 2px rgba(255,220,120,.9);}\n  .fa-wheel-canvas-holder{position:absolute;inset:14px;border-radius:50%;overflow:hidden;box-shadow:0 0 0 4px rgba(0,0,0,.15) inset;}\n  .fa-go-btn{position:absolute;top:50%;left:50%;transform:translate(-50%,-50%);width:64px;height:64px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#ff8a8a,#c81d1d);border:3px solid #ffe08a;color:#fff;font-weight:800;font-size:16px;cursor:pointer;z-index:5;box-shadow:0 4px 12px rgba(0,0,0,.5);}\n  .fa-go-btn:disabled{opacity:.5;cursor:default;}\n  .fa-pointer{position:absolute;top:-10px;left:50%;transform:translateX(-50%);z-index:10;font-size:34px;filter:drop-shadow(0 2px 3px rgba(0,0,0,.5));}\n  .fa-win-modal{position:fixed;inset:0;background:rgba(0,0,0,.6);display:none;align-items:center;justify-content:center;z-index:9999;}\n  .fa-win-modal.show{display:flex;}\n  .fa-win-box{background:#fff9e8;color:#7a3e00;border:3px solid #ffd06b;border-radius:16px;padding:24px 28px;max-width:300px;text-align:center;box-shadow:0 8px 30px rgba(0,0,0,.5);}\n  .fa-win-text{font-size:22px;font-weight:800;margin-bottom:16px;}\n  .fa-win-ok{background:linear-gradient(180deg,#ff6b6b,#d61f1f);color:#fff;border:0;border-radius:24px;padding:10px 28px;font-size:16px;font-weight:700;cursor:pointer;}\n</style>\n<link rel=\"stylesheet\" href=\"/css/modal-unify.css?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\">\n<div class=\"container dz69-1\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  <div class=\"dz69-2\">\n    <a class=\"dz69-3\" href=\"/profile\" data-back>←</a>\n  </div>\n\n  <div class=\"fa-crown-banner\">\n    <div class=\"crown\">👑</div>\n    <div class=\"ribbon\">";
            out += &(te("whl_title"));
            out += "</div>\n  </div>\n\n  <div class=\"dz69-4\">";
            out += &(te("whl_sub"));
            out += "</div>\n  <div class=\"dz69-5\">\n    ";
            out += &(te("wheel_remaining_today"));
            out += ": ";
            out += &(esc(&json!(if truthy(get(&l, "remainingToday")) { get(&l, "remainingToday").clone() } else { json!(0) })));
            out += " / ";
            out += &(te("wheel_spins_per_day"));
            out += "\n  </div>\n\n  <!-- হুইল -->\n  <div class=\"fa-wheel-wrap\">\n    <div class=\"fa-pointer\">🔻</div>\n    <div class=\"fa-wheel-ring\" id=\"wheelBulbs\"></div>\n    <div class=\"fa-wheel-canvas-holder\">\n      <canvas id=\"wheelCanvas\" width=\"272\" height=\"272\"></canvas>\n    </div>\n    <button id=\"spinBtn\" class=\"fa-go-btn\" ";
            out += &(esc(&json!(if truthy(get(status, "canSpin")) { "" } else { "disabled" })));
            out += ">GO</button>\n  </div>\n\n  ";
            if l.get("loadError").is_some() && truthy(get(&l, "loadError")) {
            out += "\n    <!-- error-fallback status অবজেক্টে canSpin:false থাকে, যা নিচের\n         \"আজ স্পিন করা হয়ে গেছে\" শাখায় পড়ে যেত — ইউজার ভাবত সে স্পিন করে\n         ফেলেছে, অথচ আসলে ডেটা লোডই হয়নি। তাই আলাদা শাখা। -->\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(te("common_stats_load_failed"));
            out += "\n    </div>\n  ";
            } else if truthy(get(status, "locked")) {
            out += "\n    <div class=\"dz69-6\">\n      🔒 ";
            out += &(te("whl_locked"));
            out += "<br>\n      ";
            out += &(te("whl_locked_sub"));
            out += "\n    </div>\n  ";
            } else if !truthy(get(status, "canSpin")) {
            out += "\n    <div class=\"dz69-6\">\n      ✅ ";
            out += &(te("whl_done"));
            if truthy(get(status, "prize")) {
            out += " — ";
            out += &(te("wheel_you_got"));
            out += " <strong class=\"dz69-7\">";
            out += &(esc(get(status, "prize")));
            out += " ";
            out += &(te("taka"));
            out += "</strong>";
            }
            out += "।<br>\n      ";
            out += &(te("whl_come_back"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"dz69-8\" id=\"result\"></div>\n\n  <!-- স্পিন হিস্ট্রি / প্রাইজ লগ -->\n  <div class=\"dz69-9\">\n    <div class=\"dz69-10\">🧾 ";
            out += &(te("whl_history"));
            out += "</div>\n    ";
            if truthy(get(&l, "history")) && get(&l, "history").as_array().map_or(0, |a| a.len()) > 0 {
            out += "\n      ";
            for h in get(&l, "history").as_array().cloned().unwrap_or_default() { let h = &h;
            out += "\n        <div class=\"dz69-11\">\n          <span class=\"dz69-12\">";
            out += &(esc(&json!(locale_day(Some(get(h, "spin_date")), en))));
            out += "</span>\n          <span class=\"dz69-13\">+";
            out += &(esc(get(h, "prize")));
            out += " ";
            out += &(te("taka"));
            out += "</span>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"dz69-14\">";
            out += &(te("whl_no_history"));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n\n</div>\n\n<div class=\"fa-win-modal pu-overlay\" id=\"winModal\" role=\"dialog\" aria-live=\"polite\"><div class=\"fa-win-box pu-card\"><div class=\"fa-win-text pu-title\" id=\"winText\"></div><button type=\"button\" class=\"fa-win-ok pu-btn-gold\" id=\"winOk\">";
            out += &(te("wheel_ok"));
            out += "</button></div></div>\n<script src=\"/js/vendor/confetti.browser.js\"></script>\n<script type=\"application/json\" id=\"profile-wheelConfig\">";
            out += &(json_safe(json!({"segmentCount": js_num_value({ let n = js_num(Some(get(&l, "segmentCount"))); if n == 0.0 || n.is_nan() { 12.0 } else { n } }), "segments": get(&l, "segments").as_array().map(|a| a.iter().map(|v| js_num_value(js_num(Some(v)))).collect::<Vec<_>>()).unwrap_or_default()})));
            out += "</script>\n<script src=\"/js/views/profile-wheel.js\"></script>\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "promotions" => {
            let pp_banner_titles: Vec<String> = (1..=10).map(|n| t(&format!("pp_banner_{n}"))).collect();
            let pp_dyn: Vec<Value> = get(get(&l, "promoPopup"), "slides").as_array().cloned().unwrap_or_default().into_iter().filter(|sl| truthy(get(sl, "image")) && !truthy(get(sl, "stock"))).collect();
            let pp_ann: Vec<Value> = get(&l, "activeAnnouncements").as_array().cloned().unwrap_or_default().into_iter().filter(|a| matches!(get(a, "type").as_str(), Some("popup" | "inapp"))).collect();
            let pp_lang = if get(&l, "lang").as_str() == Some("en") { "en" } else { "bn" };
            let pp_note = |pi: i64| -> Option<String> { match pi { 1 => Some(t("pp_note_1")), 4 => Some(t("pp_note_4")), 10 => Some(t("pp_note_10")), _ => None } };
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz54-1 { padding: 0; background: var(--bg-dark); min-height: 100vh; padding-bottom: 80px; }\n  .dz54-2 { background: var(--grad-primary); padding: 20px; display: flex; align-items: center; gap: 15px; position: sticky; top: 0; z-index: 100; }\n  .dz54-3 { color: var(--text-main); font-size: 18px; font-weight: bold; margin: 0; }\n  .dz54-4 { padding: 15px; }\n  .dz54-5 { border-radius: 20px; overflow: hidden; border: 1px solid var(--gold); background: var(--bg-surface); }\n  .dz54-6 { height: 140px; background: linear-gradient(135deg, #006519, #004d13); display: flex; align-items: center; justify-content: center; position: relative; }\n  .dz54-7 { font-family: 'Teko', sans-serif; font-size: 32px; color: #fff; line-height: 1; }\n  .dz54-8 { font-size: 12px; color: #fff; margin-top: 5px; }\n  .dz54-9 { padding: 15px; background: var(--bg-surface); }\n  .dz54-10 { font-size: 13px; color: var(--text-muted); line-height: 1.5; }\n  .dz54-11 { font-size: 11px; color: var(--text-accent); font-weight: bold; }\n  .dz54-12 { background: var(--grad-gold); color: #000; border: none; padding: 8px 20px; border-radius: 20px; font-size: 12px; font-weight: bold; }\n  .dz54-13 { border-radius: 20px; overflow: hidden; border: 1px solid var(--border-glass); background: var(--bg-surface); }\n  .dz54-14 { height: 140px; background: linear-gradient(135deg, #1e3a8a, #1e1b4b); display: flex; align-items: center; justify-content: center; position: relative; }\n  .dz54-15 { font-family: 'Teko', sans-serif; font-size: 32px; color: #60a5fa; line-height: 1; }\n  .dz54-16 { font-size: 12px; color: var(--text-main); margin-top: 5px; }\n  .dz54-17 { font-size: 11px; color: #60a5fa; font-weight: bold; }\n  .dz54-18 { background: #3473DA; color: #fff; border: none; padding: 8px 20px; border-radius: 20px; font-size: 12px; font-weight: bold; }\n  .dz54-19 { height: 140px; background: linear-gradient(135deg, #7c2d12, #450a0a); display: flex; align-items: center; justify-content: center; position: relative; }\n  .dz54-20 { font-family: 'Teko', sans-serif; font-size: 32px; color: #f87171; line-height: 1; }\n  .dz54-21 { font-size: 11px; color: #f87171; font-weight: bold; }\n  .dz54-22 { padding: 8px 20px; border-radius: 20px; font-size: 12px; color: var(--text-main); border-color: rgba(255,255,255,0.1); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im54-1 { display: flex; flex-direction: column; gap: 20px; }\n  .im54-2 { font-size: 80px; opacity: 0.1; position: absolute; right: 20px; }\n  .im54-3 { text-align: center; z-index: 1; }\n  .im54-4 { display: flex; justify-content: space-between; align-items: center; margin-top: 15px; }\n\n  /* Part 4: responsive promotion panels; existing EJS and action hooks retained */\n  .dz54-4{padding:clamp(12px,3vw,18px)}\n  .im54-1{gap:14px}\n  .dz54-5,.dz54-13{border-radius:18px;box-shadow:0 6px 18px rgba(0,0,0,.12)}\n  .dz54-6,.dz54-14,.dz54-19{min-height:124px;height:auto;padding:18px 14px}\n  .dz54-9{padding:clamp(12px,3vw,16px)}\n  .im54-3{width:100%;min-width:0}\n  .im54-4{gap:12px;flex-wrap:wrap}\n  .dz54-10{line-height:1.6;overflow-wrap:anywhere}\n  .dz54-12,.dz54-18,.dz54-22{min-height:40px;padding:9px 16px;white-space:nowrap}\n  @media(max-width:420px){\n    .dz54-2{padding:14px 16px}\n    .dz54-4{padding:12px}\n    .dz54-6,.dz54-14,.dz54-19{min-height:112px;padding:16px 12px}\n    .im54-2{right:12px;font-size:64px}\n    .im54-4{align-items:stretch;flex-direction:column;gap:10px}\n    .im54-4>button{width:100%}\n  }\n  @media(prefers-reduced-motion:reduce){.dz54-12,.dz54-18,.dz54-22{transition:none}}\n\n</style>\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* সব প্রমোশনাল ব্যানার + পপআপ অফার সেকশন */\n  .pp-sec { padding: clamp(12px,3vw,18px) clamp(12px,3vw,18px) 0; }\n  .pp-sec-title { display: flex; align-items: center; gap: 8px; margin: 0 0 12px; font-size: 16px; font-weight: 800; color: var(--text-main); }\n  .pp-sec-title i { color: var(--gold, #eab308); }\n  .pp-list { display: flex; flex-direction: column; gap: 14px; }\n  .pp-card { display: block; border-radius: 16px; overflow: hidden; border: 1px solid var(--border-glass, rgba(255,255,255,.1)); background: var(--bg-surface); scroll-margin-top: 80px; text-decoration: none; color: inherit; box-shadow: 0 6px 18px rgba(0,0,0,.18); }\n  .pp-card:target { border-color: var(--gold, #eab308); box-shadow: 0 0 0 2px var(--gold, #eab308); }\n  .pp-card img { display: block; width: 100%; height: auto; }\n  .pp-cap { padding: 10px 14px 12px; }\n  .pp-cap b { display: block; font-size: 14px; color: var(--text-main); }\n  .pp-cap span { display: block; margin-top: 4px; font-size: 12.5px; line-height: 1.6; color: var(--text-muted); white-space: pre-line; overflow-wrap: anywhere; }\n  .pp-popgrid { display: grid; grid-template-columns: 1fr; gap: 14px; }\n  @media (min-width: 560px) { .pp-popgrid { grid-template-columns: 1fr 1fr; } }\n</style>\n\n<div class=\"container dz54-1\">\n\n  <!-- Header -->\n  <div class=\"dz54-2\">\n    <h1 class=\"dz54-3\">";
            out += &(te("promotions_title"));
            out += "</h1>\n  </div>\n\n  ";
            // ppBannerTitles/ppDyn/ppAnn/ppLang/ppNotes ওপরে হিসাব করা
            out += "\n  <!-- সব প্রমোশনাল ব্যানার (হোম স্লাইডারের ১০টা; স্লাইডার থেকে চাপলে সংশ্লিষ্ট কার্ডে স্ক্রল করে) -->\n  <section class=\"pp-sec\" aria-label=\"";
            out += &(te("pp_sec_all"));
            out += "\">\n    <h2 class=\"pp-sec-title\"><i class=\"fas fa-gift\"></i> ";
            out += &(te("pp_sec_all"));
            out += "</h2>\n    <div class=\"pp-list\">\n      ";
            for pi in 1..=10i64 {
            out += "\n      <div class=\"pp-card\" id=\"promo-";
            out += &(esc(&json!(pi)));
            out += "\">\n        <img src=\"/images/promo-banners/banner-";
            out += &(esc(&json!(pi)));
            out += "-";
            out += &(esc(&json!(pp_lang)));
            out += ".webp\" alt=\"";
            out += &(esc(&json!(pp_banner_titles[(pi - 1) as usize].clone())));
            out += "\" loading=\"";
            out += &(esc(&json!(if pi <= 2 { "eager" } else { "lazy" })));
            out += "\" decoding=\"async\" width=\"1200\" height=\"446\">\n        ";
            if pp_note(pi).is_some() {
            out += "<div class=\"pp-cap\"><span>";
            out += &(esc(&json!(pp_note(pi).unwrap_or_default())));
            out += "</span></div>";
            }
            out += "\n      </div>\n      ";
            }
            out += "\n    </div>\n  </section>\n\n  <!-- ওয়েবসাইট খুললে যে পপআপগুলো দেখায়, সেগুলোও এখানে স্থায়ীভাবে দেখা যাবে -->\n  <section class=\"pp-sec\" aria-label=\"";
            out += &(te("pp_sec_popup"));
            out += "\">\n    <h2 class=\"pp-sec-title\"><i class=\"fas fa-bell\"></i> ";
            out += &(te("pp_sec_popup"));
            out += "</h2>\n    <div class=\"pp-popgrid\">\n      ";
            for pj in 1..=4i64 {
            out += "\n      <div class=\"pp-card\" id=\"popup-";
            out += &(esc(&json!(pj)));
            out += "\">\n        <img src=\"/images/popups/offer-";
            out += &(esc(&json!(pj)));
            out += "-";
            out += &(esc(&json!(pp_lang)));
            out += ".webp\" alt=\"";
            out += &(esc(&json!(t(&format!("pp_pop_{pj}")))));
            out += "\" loading=\"lazy\" decoding=\"async\" width=\"900\" height=\"1206\">\n      </div>\n      ";
            }
            out += "\n      ";
            for (i, sl) in pp_dyn.iter().enumerate() { let i = i as i64; let sl = sl;
            out += "\n      ";
            let tag = if truthy(get(sl, "link")) { "a" } else { "div" };
            out += "\n      <";
            out += &(esc(&json!(tag)));
            out += " class=\"pp-card\" id=\"popup-x";
            out += &(esc(&json!(i + 1)));
            out += "\"";
            if truthy(get(sl, "link")) {
            out += " href=\"";
            out += &(esc(get(sl, "link")));
            out += "\"";
            }
            out += ">\n        <img src=\"";
            out += &(esc(get(sl, "image")));
            out += "\" alt=\"";
            out += &(esc(get(sl, "title")));
            out += "\" loading=\"lazy\" decoding=\"async\">\n        ";
            if truthy(get(sl, "title")) || truthy(get(sl, "text")) {
            out += "<div class=\"pp-cap\">";
            if truthy(get(sl, "title")) {
            out += "<b>";
            out += &(esc(get(sl, "title")));
            out += "</b>";
            }
            if truthy(get(sl, "text")) {
            out += "<span>";
            out += &(esc(get(sl, "text")));
            out += "</span>";
            }
            out += "</div>";
            }
            out += "\n      </";
            out += &(esc(&json!(tag)));
            out += ">\n      ";
            }
            out += "\n      ";
            for (i, a) in pp_ann.iter().enumerate() { let i = i as i64; let a = a;
            out += "\n      <div class=\"pp-card\" id=\"notice-";
            out += &(esc(&json!(i + 1)));
            out += "\">\n        <div class=\"pp-cap\"><b>";
            out += &(esc(&json!(if pp_lang == "en" && truthy(get(a, "title_en")) { text(get(a, "title_en")) } else { or(get(a, "title_bn"), "") })));
            out += "</b><span>";
            out += &(esc(&json!(if pp_lang == "en" && truthy(get(a, "message_en")) { text(get(a, "message_en")) } else { or(get(a, "message_bn"), "") })));
            out += "</span></div>\n      </div>\n      ";
            }
            out += "\n    </div>\n  </section>\n\n</div>\n\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n";
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "partials-floating-promo", json!({})));
            out += "\n";
            out
        }
        _ => String::new(),
    }
}

// partials.rs-এর helper-এর নকল (ওই ফাইল না ছুঁয়ে); inc/admin_layout super::render ডাকে
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}
fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
}
fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}
fn js_num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_num_str(s),
        Some(Value::Array(a)) => js_num_str(&a.iter()
            .map(|x| if x.is_null() { String::new() } else { text(x) })
            .collect::<Vec<_>>().join(",")),
        Some(_) => f64::NAN,
    }
}
fn js_num_str(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() { return 0.0; }
    match s {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return i64::from_str_radix(rest, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    s.parse().unwrap_or(f64::NAN)
}
fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}
fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}
fn locale_num(v: Option<&Value>, en: bool) -> String {
    let n = js_num(v);
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.3}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let out = format!("{}{}{}", if n.is_sign_negative() { "-" } else { "" }, group_num(whole, en),
        if frac.is_empty() { String::new() } else { format!(".{frac}") });
    if en { out } else { bangla_digits(&out) }
}
fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
}
fn group_num(whole: &str, en: bool) -> String {
    if en {
        let mut g = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 { g.push(','); }
            g.push(c);
        }
        g
    } else if whole.len() > 3 {
        let (head, tail) = whole.split_at(whole.len() - 3);
        let mut g = String::new();
        for (i, c) in head.chars().enumerate() {
            if i > 0 && (head.len() - i) % 2 == 0 { g.push(','); }
            g.push(c);
        }
        format!("{g},{tail}")
    } else { whole.to_string() }
}
fn encode_uri(s: &str) -> String { s.bytes().map(|b| match b { b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'-'|b'_'|b'.'|b'~'|b'!'|b'*'|b'\''|b'('|b')' => (b as char).to_string(), _ => format!("%{b:02X}") }).collect() }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }
fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}
/// JS String#replace(লেখা, লেখা): প্রথম মিল, $&, $$, $`, $' সহ
fn js_replace(s: &str, pat: &str, repl: &str) -> String {
    let Some(i) = s.find(pat) else { return s.into() };
    let (pre, post) = (&s[..i], &s[i + pat.len()..]);
    let mut r = String::new();
    let mut chars = repl.chars();
    while let Some(c) = chars.next() {
        if c != '$' { r.push(c); continue; }
        match chars.next() {
            Some('$') => r.push('$'),
            Some('&') => r += pat,
            Some('`') => r += pre,
            Some('\'') => r += post,
            Some(other) => { r.push('$'); r.push(other); }
            None => r.push('$'),
        }
    }
    format!("{pre}{r}{post}")
}
fn js_num_value(n: f64) -> Value {
    if !n.is_finite() { Value::Null }
    else if n == n.trunc() && n.abs() < 9.007_199_254_740_992e15 { json!(n as i64) }
    else { json!(n) }
}
fn date_ms(v: Option<&Value>) -> Option<i64> {
    match v {
        None => None,
        Some(Value::Null) => Some(0),
        Some(Value::Bool(b)) => Some(i64::from(*b)),
        Some(Value::Number(x)) => x.as_f64().filter(|f| f.is_finite()).map(|f| f as i64),
        Some(Value::String(s)) => parse_iso_ms(s),
        Some(_) => None,
    }
}
fn parse_iso_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |a: usize, z: usize| -> Option<i64> {
        let t = s.get(a..z)?;
        if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) { return None; }
        t.parse().ok()
    };
    if b.len() < 10 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') { return None; }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match mo { 2 => if leap { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, 1..=12 => 31, _ => return None };
    if d < 1 || d > last { return None; }
    let (mut h, mut min, mut sec, mut ms, mut off) = (0i64, 0i64, 0i64, 0i64, 0i64);
    if b.len() > 10 {
        if !matches!(b[10], b'T' | b' ') || b.get(13) != Some(&b':') { return None; }
        h = num(11, 13)?;
        min = num(14, 16)?;
        let mut i = 16;
        if b.get(i) == Some(&b':') { sec = num(17, 19)?; i = 19; }
        if b.get(i) == Some(&b'.') {
            let start = i + 1;
            let mut end = start;
            while b.get(end).is_some_and(u8::is_ascii_digit) { end += 1; }
            if end == start { return None; }
            ms = format!("{:0<3}", &s[start..end.min(start + 3)]).parse().ok()?;
            i = end;
        }
        match b.get(i) {
            None => {}
            Some(b'Z') if i + 1 == b.len() => {}
            Some(&sign @ (b'+' | b'-')) => {
                let rest = s.get(i + 1..)?.replace(':', "");
                if rest.len() != 4 || !rest.bytes().all(|c| c.is_ascii_digit()) { return None; }
                off = rest[..2].parse::<i64>().ok()? * 60 + rest[2..].parse::<i64>().ok()?;
                if sign == b'-' { off = -off; }
            }
            _ => return None,
        }
        if h > 23 || min > 59 || sec > 59 { return None; }
    }
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((((days * 24 + h) * 60 + min - off) * 60 + sec) * 1000 + ms)
}
fn ymd_hms(ms: i64) -> (i64, i64, i64, i64, i64, i64) {
    let (days, rest) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60)
}
fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
}
fn locale_day(v: Option<&Value>, en: bool) -> String {
    let s = locale_date(v, en);
    s.split(", ").next().unwrap_or(&s).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night_batch1_user() {
        let out = r("accumulator", json!({"cspNonce":"n","matches":[{"title":"A<x>","sport":"football","match_id":1,"markets":[{"market_id":2,"market_name":"M","odds":{"Home":1.5}}]}],"myAccas":[{"status":"won","selection_count":2,"boost_percent":10,"stake":100,"total_odd":3,"potential_win":300,"selections":[{"status":"won","market_name":"M","runner":"R<x>","odd":1.5}]}]}));
        assert!(out.contains("A&lt;x&gt;") && out.contains("data-odd=\"1.5\"") && out.contains("R&lt;x&gt;") && out.contains("accumulatorConfig") && out.contains("footer-copyright"), "{out}");
        let out = r("my-bets", json!({"cspNonce":"n"}));
        assert!(out.contains("myBetsConfig") && out.contains("mybets_tab_all") && out.contains("lpPromo") && out.contains("pub-bottom-nav"), "{out}");
        let out = r("partials-announcements", json!({"lang":"en","cspNonce":"n","activeAnnouncements":[{"id":1,"type":"banner","title_en":"B<x>","message_en":"BM"},{"id":2,"type":"scrolling","message_en":"tick"},{"id":3,"type":"popup","title_en":"P","message_en":"PM"}]}));
        assert!(out.contains("B&lt;x&gt;") && out.contains("tick") && out.contains("bet420AnnouncePopupOverlay") && out.contains("ann_close"), "{out}");
        assert!(r("partials-announcements", json!({"cspNonce":"n"})).contains("ann_ticker_1"));
        let out = r("partials-floating-promo", json!({"lang":"en","cspNonce":"n","promoPopup":{"slides":[]}}));
        assert!(out.contains("offer-1-en.webp") && out.contains("lpPromo") && out.contains("drp_taken"), "{out}");
        assert!(!r("partials-floating-promo", json!({"isAgentUser":true})).contains("lpPromo"));
        let out = r("partials-footer", json!({"cspNonce":"n","siteName":"Bet<x>","showHomeFeatures":true}));
        assert!(out.contains("Bet&lt;x&gt;") && out.contains("footer_license_title") && out.contains("BMM"), "{out}");
        assert!(!r("partials-footer", json!({"cspNonce":"n","siteName":"Bet"})).contains("BMM"));
        let out = r("partials-header", json!({"cspNonce":"n","pageTitle":"T<x>","pageSubtitle":"S"}));
        assert!(out.contains("T&lt;x&gt;") && out.contains("admin-page-subtitle"), "{out}");
        let out = r("partials-sidebar", json!({"activePage":"users","assetVersion":"v2"}));
        assert!(out.contains("bg-blue-600") && out.contains("brand.css?v=v2"), "{out}");
        let out = r("partials-tournament-showcase", json!({"cspNonce":"n","lang":"en","user":{"username":"mahmud"}}));
        assert!(out.contains("rakib_h") && out.contains("3,820") && out.contains("25,000") && out.contains("tshow-cut") && out.contains(">M</div>"), "{out}");
        let out = r("profile-share", json!({"cspNonce":"n","baseUrl":"https://bet420.net","user":{"referral_code":"REF<x>"},"share":{"bonus":20,"claimed":false}}));
        assert!(out.contains("register?ref=REF&lt;x&gt;") && out.contains("REF%3Cx%3E") && out.contains("wa.me") && out.contains("shr_title"), "{out}");
        let out = r("profile-streak", json!({"cspNonce":"n","csrfToken":"c","streak":{"current":3,"best":5,"nextMilestone":7,"nextMultiplier":2,"pending":[{"streak":3,"amount":50,"id":9}],"milestones":[{"streak":3,"multiplier":1.5},{"streak":7,"multiplier":2}],"history":[{"description":"win<x>","created_at":"2026-01-02T03:04:05.000Z","amount":25}]}}));
        assert!(out.contains("win&lt;x&gt;") && out.contains("stk_title") && out.contains("rwd-claim-btn") && out.contains("✅") && out.contains("🔒"), "{out}");
        assert!(r("profile-streak", json!({"cspNonce":"n","loadError":true,"streak":null})).contains("common_stats_load_failed"));
        let out = r("profile-wheel", json!({"cspNonce":"n","assetVersion":"v1","remainingToday":2,"status":{"canSpin":true,"locked":false,"prize":100},"segmentCount":4,"segments":[10,20,30,40],"history":[{"spin_date":"2026-01-02T03:04:05.000Z","prize":50}]}));
        assert!(out.contains("whl_title") && out.contains("segmentCount") && out.contains("[10,20,30,40]"), "{out}");
        assert!(r("profile-wheel", json!({"cspNonce":"n","remainingToday":0,"status":{"locked":true,"canSpin":false},"history":[]})).contains("whl_locked"));
        let out = r("promotions", json!({"cspNonce":"n","lang":"en","promoPopup":{"slides":[{"image":"/x.webp","link":"https://e","title":"T<x>","text":"tx"},{"image":"/s.webp","stock":true}]},"activeAnnouncements":[{"type":"popup","title_en":"A<x>","message_en":"M","title_bn":"bn","message_bn":"bm"}]}));
        assert!(out.contains("banner-10-en.webp") && out.contains("T&lt;x&gt;") && out.contains("A&lt;x&gt;") && !out.contains("<img src=\"/s.webp\"") && out.contains("lpPromo"), "{out}");
        assert!(r("promotions", json!({"cspNonce":"n"})).contains("banner-1-bn.webp"));
        for p in ["accumulator", "my-bets", "partials/announcements", "partials/floating-promo", "partials/footer", "partials/header", "partials/sidebar", "partials/tournament-showcase", "profile/share", "profile/streak", "profile/wheel", "promotions"] {
            assert!(super::super::super::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}

}

pub(crate) mod night2 {
//! night-batch-2 user পেজ — native Rust rendering (partials.rs থেকে সরানো, helper এখানে duplicate)।
use serde_json::{json, Value};
use std::path::Path;

/// night-batch-2 পেজের ছোট হিসাব
fn nb_obj(pairs: Vec<(&str, Option<Value>)>) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in pairs { if let Some(v) = v { m.insert(k.into(), v); } }
    Value::Object(m)
}

fn nb_loc_or0(v: Option<&Value>, en: bool) -> String {
    match v { Some(x) if truthy(x) => locale_num(Some(x), en), _ => locale_num(Some(&json!(0)), en) }
}

/// Number(n || 0).toLocaleString(en ? 'en-US' : 'bn-BD', {minimumFractionDigits: 2, maximumFractionDigits: 2})
fn nb_money2(v: Option<&Value>, en: bool) -> String {
    let n = match v { Some(x) if truthy(x) => js_num(Some(x)), _ => 0.0 };
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.2}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, "00"));
    let out = format!("{}{}.{frac}", if n < 0.0 { "-" } else { "" }, group_num(whole, en));
    if en { out } else { bangla_digits(&out) }
}

fn nb_st_label(s: &str, t: &dyn Fn(&str) -> String) -> String {
    match s { "won" => t("hist_won"), "lost" => t("hist_lost"), "pending" => t("hist_status_pending"),
        "void" => t("bh_status_void"), _ => String::new() }
}

/// profile/history q(over)
fn nb_q(l: &Value, f: &Value, over: &Value) -> String {
    let quick = get(f, "quick");
    let mut o: Vec<(&str, Value)> = vec![
        ("tab", get(f, "tab").clone()), ("status", get(f, "status").clone()),
        ("quick", if quick.as_str() == Some("all") { json!("") } else { quick.clone() }),
        ("from", if truthy(quick) { json!("") } else { get(f, "from").clone() }),
        ("to", if truthy(quick) { json!("") } else { get(f, "to").clone() }),
        ("all", if quick.as_str() == Some("all") { json!("1") } else { json!("") }),
    ];
    if let Some(m) = over.as_object() {
        for (k, v) in m {
            if let Some(slot) = o.iter_mut().find(|(key, _)| *key == k.as_str()) { slot.1 = v.clone(); }
            else { o.push((Box::leak(k.clone().into_boxed_str()), v.clone())); }
        }
    }
    let parts: Vec<String> = o.iter().filter(|(_, v)| truthy(v))
        .map(|(k, v)| format!("{k}={}", encode_uri(&text(v)))).collect();
    format!("/profile/{}?{}", or(get(l, "page"), "history"), parts.join("&"))
}

fn nb_tab_icon(k: &str) -> &'static str {
    match k { "hot" => "fa-fire", "slots" => "fa-dice", "live" => "fa-video", "poker" => "fa-chess-pawn",
        "esports" => "fa-gamepad", "sports" => "fa-baseball-bat-ball", "fishing" => "fa-fish",
        "lottery" => "fa-ticket", _ => "fa-dice" }
}

fn nb_tab_img(k: &str) -> bool {
    matches!(k, "hot" | "slots" | "live" | "poker" | "esports" | "sports" | "fishing" | "lottery")
}

fn nb_tab_label(k: &str, t: &dyn Fn(&str) -> String) -> String {
    match k { "hot" => t("cat_hot"), "sports" => t("cat_sports"), "live" => t("cat_live"),
        _ => { let key = format!("hc_cat_{k}"); let v = t(&key); if v == key || v.is_empty() { k.into() } else { v } } }
}

/// index url(over)
fn nb_home_url(filter: &Value, over: &Value) -> String {
    let mut parts: Vec<String> = Vec::new();
    for k in ["tab", "brand", "q", "category", "provider", "letter", "page"] {
        let v = over.get(k).unwrap_or_else(|| get(filter, k));
        if truthy(v) { parts.push(format!("{k}={}", encode_uri(&text(v)))); }
    }
    if parts.is_empty() { "/".into() } else { format!("/?{}", parts.join("&")) }
}

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}

fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
}

/// EJS <%= %> escape (ejs-utils escapeXML)
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    crate::partials::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে
fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
}

/// JS Number(v); ঘর না থাকলে undefined → NaN
fn js_num(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => js_num_str(s),
        Some(Value::Array(a)) => js_num_str(&a.iter()
            .map(|x| if x.is_null() { String::new() } else { text(x) })
            .collect::<Vec<_>>().join(",")),
        Some(_) => f64::NAN,
    }
}

/// intl.js new Date(v).toLocaleDateString('en-US'|'bn-BD') (UTC)
fn locale_day(v: Option<&Value>, en: bool) -> String {
    let s = locale_date(v, en);
    s.split(", ").next().unwrap_or(&s).to_string()
}

fn encode_uri(s: &str) -> String { s.bytes().map(|b| match b { b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'-'|b'_'|b'.'|b'~'|b'!'|b'*'|b'\''|b'('|b')' => (b as char).to_string(), _ => format!("%{b:02X}") }).collect() }

fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}

/// JS String#replace(লেখা, লেখা): প্রথম মিল, $&, $$, $`, $' সহ
fn js_replace(s: &str, pat: &str, repl: &str) -> String {
    let Some(i) = s.find(pat) else { return s.into() };
    let (pre, post) = (&s[..i], &s[i + pat.len()..]);
    let mut r = String::new();
    let mut chars = repl.chars();
    while let Some(c) = chars.next() {
        if c != '$' { r.push(c); continue; }
        match chars.next() {
            Some('$') => r.push('$'),
            Some('&') => r += pat,
            Some('`') => r += pre,
            Some('\'') => r += post,
            Some(other) => { r.push('$'); r.push(other); }
            None => r.push('$'),
        }
    }
    format!("{pre}{r}{post}")
}

/// JS === (ঘর না থাকলে undefined, null থেকে আলাদা)
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}

/// JS String(v); ঘর না থাকলে "undefined", null হলে "null"
fn string_of(v: Option<&Value>) -> String {
    match v { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(x) => text(x) }
}

fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}

/// intl.js Number#toLocaleString('en-US'|'bn-BD') (ভগ্নাংশ সর্বোচ্চ ৩ ঘর)
fn locale_num(v: Option<&Value>, en: bool) -> String {
    let n = js_num(v);
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.3}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, ""));
    let frac = frac.trim_end_matches('0');
    let out = format!("{}{}{}", if n.is_sign_negative() { "-" } else { "" }, group_num(whole, en),
        if frac.is_empty() { String::new() } else { format!(".{frac}") });
    if en { out } else { bangla_digits(&out) }
}

fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
}

/// সংখ্যার পূর্ণ অংশে কমা: en হলে হাজার, নইলে লাখ (en-IN/bn-BD)
fn group_num(whole: &str, en: bool) -> String {
    if en {
        let mut g = String::new();
        for (i, c) in whole.chars().enumerate() {
            if i > 0 && (whole.len() - i) % 3 == 0 { g.push(','); }
            g.push(c);
        }
        g
    } else if whole.len() > 3 {
        let (head, tail) = whole.split_at(whole.len() - 3);
        let mut g = String::new();
        for (i, c) in head.chars().enumerate() {
            if i > 0 && (head.len() - i) % 2 == 0 { g.push(','); }
            g.push(c);
        }
        format!("{g},{tail}")
    } else { whole.to_string() }
}

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}

/// new Date(v).getTime(); v JSON-এ ISO লেখা হয়ে আসে
fn date_ms(v: Option<&Value>) -> Option<i64> {
    match v {
        None => None,
        Some(Value::Null) => Some(0),
        Some(Value::Bool(b)) => Some(i64::from(*b)),
        Some(Value::Number(x)) => x.as_f64().filter(|f| f.is_finite()).map(|f| f as i64),
        Some(Value::String(s)) => parse_iso_ms(s),
        Some(_) => None,
    }
}

/// (বছর, মাস, দিন, ঘণ্টা, মিনিট, সেকেন্ড) UTC
fn ymd_hms(ms: i64) -> (i64, i64, i64, i64, i64, i64) {
    let (days, rest) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d, rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60)
}

/// JS Number(লেখা)
fn js_num_str(s: &str) -> f64 {
    let s = s.trim();
    if s.is_empty() { return 0.0; }
    match s {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0b", 2), ("0B", 2), ("0o", 8), ("0O", 8)] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return i64::from_str_radix(rest, radix).map_or(f64::NAN, |n| n as f64);
        }
    }
    s.parse().unwrap_or(f64::NAN)
}

fn parse_iso_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let num = |a: usize, z: usize| -> Option<i64> {
        let t = s.get(a..z)?;
        if t.is_empty() || !t.bytes().all(|c| c.is_ascii_digit()) { return None; }
        t.parse().ok()
    };
    if b.len() < 10 || b.get(4) != Some(&b'-') || b.get(7) != Some(&b'-') { return None; }
    let (y, mo, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let last = match mo { 2 => if leap { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, 1..=12 => 31, _ => return None };
    if d < 1 || d > last { return None; }
    let (mut h, mut min, mut sec, mut ms, mut off) = (0i64, 0i64, 0i64, 0i64, 0i64);
    if b.len() > 10 {
        if !matches!(b[10], b'T' | b' ') || b.get(13) != Some(&b':') { return None; }
        h = num(11, 13)?;
        min = num(14, 16)?;
        let mut i = 16;
        if b.get(i) == Some(&b':') { sec = num(17, 19)?; i = 19; }
        if b.get(i) == Some(&b'.') {
            let start = i + 1;
            let mut end = start;
            while b.get(end).is_some_and(u8::is_ascii_digit) { end += 1; }
            if end == start { return None; }
            ms = format!("{:0<3}", &s[start..end.min(start + 3)]).parse().ok()?;
            i = end;
        }
        match b.get(i) {
            None => {}
            Some(b'Z') if i + 1 == b.len() => {}
            Some(&sign @ (b'+' | b'-')) => {
                let rest = s.get(i + 1..)?.replace(':', "");
                if rest.len() != 4 || !rest.bytes().all(|c| c.is_ascii_digit()) { return None; }
                off = rest[..2].parse::<i64>().ok()? * 60 + rest[2..].parse::<i64>().ok()?;
                if sign == b'-' { off = -off; }
            }
            _ => return None,
        }
        if h > 23 || min > 59 || sec > 59 { return None; }
    }
    let yy = if mo <= 2 { y - 1 } else { y };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some((((days * 24 + h) * 60 + min - off) * 60 + sec) * 1000 + ms)
}


#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                   t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "coins" => {
            let transactions = get(&l, "transactions").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .sp43-1.sp43-1 { text-align: center; color: var(--muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz84-1 { font-size: .8rem; color: var(--muted); }\n  .dz84-2 { font-size: .75rem; background: var(--card2); padding: 3px 8px; border-radius: 20px; }\n  .dz84-3 { font-weight: 700; }\n  .dz84-4 { font-size: .85rem; color: var(--muted); margin-bottom: .5rem; }\n  .dz84-5 { color: var(--muted); font-size: .85rem; margin-bottom: 1rem; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im85-1 { font-size: .85rem; }\n  .im85-2 { margin-bottom: 1.5rem; }\n  .im85-3 { text-align: center; }\n  .im85-4 { font-size: 3rem; margin-bottom: .5rem; }\n  .im85-5 { margin-bottom: .5rem; }\n  .im85-6 { width: 100%; justify-content: center; }\n</style>\n\n";
            out += &inc(root, &l, lang, stamp, "navbar", json!({}));
            out += "\n<div class=\"container page\">\n  ";
            out += &inc(root, &l, lang, stamp, "flash", json!({}));
            out += "\n  <div class=\"layout-main\">\n    <div>\n      <div class=\"card\">\n        <div class=\"card-header\">💰 ";
            out += &(te("transaction_history"));
            out += "</div>\n        <table class=\"table\">\n          <thead><tr><th>";
            out += &(te("date"));
            out += "</th><th>";
            out += &(te("type"));
            out += "</th><th>";
            out += &(te("description"));
            out += "</th><th>";
            out += &(te("amount"));
            out += "</th></tr></thead>\n          <tbody>\n            ";
            if transactions.is_empty() {
            out += "\n              <tr><td class=\"sp43-1\" colspan=\"4\">";
            out += &(te("no_transactions_yet"));
            out += "</td></tr>\n            ";
            }
            out += "\n            ";
            for tx in &transactions {
            out += "\n              <tr>\n                <td class=\"dz84-1\">";
            out += &(esc(&json!(locale_day(tx.get("created_at"), lang != "bn"))));
            out += "</td>\n                <td><span class=\"dz84-2\">";
            out += &(esc(get(tx, "type")));
            out += "</span></td>\n                <td class=\"im85-1\">";
            out += &(esc(get(tx, "description")));
            out += "</td>\n                <td class=\"";
            out += &(if js_num(tx.get("amount")) > 0.0 { "tx-positive".to_string() } else { "tx-negative".to_string() });
            out += " dz84-3\">\n                  ";
            out += &(if js_num(tx.get("amount")) > 0.0 { "+".to_string() } else { String::new() });
            out += &(esc(get(tx, "amount")));
            out += " 🪙\n                </td>\n              </tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n    <div>\n      <div class=\"stat-card im85-2\">\n        <div class=\"dz84-4\">💰 ";
            out += &(te("your_balance"));
            out += "</div>\n        <div class=\"stat-number\">";
            out += &(esc(get(&l, "coins")));
            out += "</div>\n        <div class=\"stat-label\">";
            out += &(te("coins_label"));
            out += "</div>\n      </div>\n      <div class=\"card\">\n        <div class=\"card-body im85-3\">\n          <div class=\"im85-4\">🎁</div>\n          <h3 class=\"im85-5\">";
            out += &(te("daily_bonus"));
            out += "</h3>\n          <p class=\"dz84-5\">";
            out += &(te("daily_bonus_desc"));
            out += "</p>\n          <button data-claim-bonus class=\"btn btn-gold im85-6\">";
            out += &(te("claim_bonus_btn"));
            out += "</button>\n        </div>\n      </div>\n    </div>\n  </div>\n</div>\n<script src=\"/js/views/coins.js\"></script>\n";
            out += &inc(root, &l, lang, stamp, "partials-footer", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "bottom-nav", json!({"activePage": "profile"}));
            out += "\n";
            out += "\n";
            out += &inc(root, &l, lang, stamp, "partials-floating-promo", json!({}));
            out += "\n</body></html>\n";
            out
        }
        "extra-invitation" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz51-1 { text-align: center; padding: 40px 20px; border-radius: 24px; }\n  .dz51-2 { color: var(--text-main); margin-bottom: 10px; }\n  .dz51-3 { color: var(--text-muted); font-size: 14px; margin-bottom: 30px; }\n  .dz51-4 { padding: 20px; border-radius: 16px; background: rgba(245, 158, 11, 0.05); border: 1px dashed var(--gold); }\n  .dz51-5 { font-size: 12px; color: var(--text-muted); margin-bottom: 10px; }\n  .dz51-6 { font-family: 'Teko', sans-serif; font-size: 36px; color: var(--text-accent); font-weight: 700; letter-spacing: 4px; }\n  .dz51-link { margin-top: 12px; font-size: 13px; line-height: 1.5; color: var(--text-main); word-break: break-all; user-select: all; }\n  .dz51-7 { margin-top: 15px; border-radius: 20px; padding: 8px 30px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im51-1 { padding-top: 20px; }\n  .im51-2 { font-size: 60px; margin-bottom: 20px; }\n  .im51-3 { display: grid; grid-template-columns: 1fr 1fr; gap: 15px; margin-top: 30px; }\n  /* সোশ্যাল শেয়ার বাটন গ্রিড */\n  .sh51-title { margin-top: 30px; font-size: 13px; color: var(--text-muted); text-align: center; }\n  .sh51-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; margin-top: 12px; }\n  .sh51-btn { display: flex; flex-direction: column; align-items: center; gap: 6px; padding: 12px 4px; border-radius: 14px; text-decoration: none; font-size: 12px; color: #fff; border: none; }\n  .sh51-btn svg { width: 22px; height: 22px; fill: #fff; }\n  .sh51-whatsapp { background: #25D366; }\n  .sh51-messenger { background: #0084FF; }\n  .sh51-facebook  { background: #1877F2; }\n  .sh51-instagram { background: linear-gradient(45deg,#f58529,#dd2a7b,#8134af,#515bd4); }\n  .sh51-viber     { background: #7360F2; }\n  .sh51-imo       { background: #23A2E1; }\n</style>\n\n";
            out += &inc(root, &l, lang, stamp, "navbar", json!({}));
            out += "\n\n<div class=\"container page im51-1\">\n    <div class=\"card glass dz51-1\">\n        <div class=\"im51-2\">✉️</div>\n        <h2 class=\"dz51-2\">";
            out += &(te("invite_friends_title"));
            out += "</h2>\n        <p class=\"dz51-3\">";
            out += &(te("invite_friends_desc"));
            out += "</p>\n\n        <div class=\"glass dz51-4\">\n            <p class=\"dz51-5\">";
            out += &(te("your_referral_code"));
            out += "</p>\n            <div class=\"dz51-6\">\n                ";
            out += &(esc(get(&l, "referralCode")));
            out += "\n            </div>\n            <div class=\"dz51-link\" data-ref-link>";
            out += &(esc(get(&l, "referralLink")));
            out += "</div>\n            <button data-copy-ref class=\"btn btn-primary dz51-7\">";
            out += &(te("copy"));
            out += "</button>\n        </div>\n\n        <div class=\"im51-3\">\n            <div class=\"stat-card\">\n                <div class=\"stat-value\">";
            out += &(esc(get(&l, "referralCount")));
            out += "</div>\n                <div class=\"stat-label\">";
            out += &(te("total_referrals"));
            out += "</div>\n            </div>\n            <div class=\"stat-card\">\n                <div class=\"stat-value\">৳ ";
            out += &(esc(&json!(nb_loc_or0(l.get("bonusEarned"), en))));
            out += "</div>\n                <div class=\"stat-label\">";
            out += &(te("bonus_earned"));
            out += "</div>\n            </div>\n        </div>\n<p class=\"sh51-title\">";
            out += &(te("share"));
            out += "</p>\n<div class=\"sh51-grid\">\n    <a class=\"sh51-btn sh51-whatsapp\" data-share=\"whatsapp\" rel=\"noopener\" target=\"_blank\">\n        <svg viewBox=\"0 0 24 24\"><path d=\"M12.04 2C6.58 2 2.13 6.45 2.13 11.91c0 1.75.46 3.45 1.32 4.95L2.05 22l5.25-1.38a9.9 9.9 0 0 0 4.74 1.21h.01c5.46 0 9.91-4.45 9.91-9.91C21.96 6.45 17.5 2 12.04 2zm5.8 14.16c-.24.68-1.4 1.32-1.93 1.4-.5.08-1.13.11-1.82-.11-.42-.13-.96-.31-1.65-.6-2.9-1.25-4.8-4.15-4.94-4.34-.14-.19-1.18-1.57-1.18-3 0-1.42.75-2.12 1.02-2.41.27-.28.58-.35.78-.35h.56c.18 0 .42-.02.65.5.24.53.82 1.86.9 2 .07.14.12.3.02.48-.09.19-.14.3-.28.46-.14.16-.29.36-.42.48-.14.13-.29.28-.12.55.16.28.72 1.19 1.55 1.93 1.07.95 1.97 1.25 2.24 1.39.28.14.44.12.6-.07.16-.19.68-.79.87-1.06.18-.28.37-.23.62-.14.25.09 1.6.75 1.87.89.28.14.46.21.53.33.07.12.07.68-.17 1.36z\"/></svg>\n        WhatsApp\n    </a>\n    <a class=\"sh51-btn sh51-messenger\" data-share=\"messenger\" rel=\"noopener\">\n        <svg viewBox=\"0 0 24 24\"><path d=\"M12 2C6.48 2 2 6.15 2 11.27c0 2.9 1.44 5.49 3.7 7.19V22l3.38-1.86c.9.25 1.86.38 2.92.38 5.52 0 10-4.15 10-9.27S17.52 2 12 2zm.99 12.46-2.55-2.72-4.98 2.72 5.48-5.82 2.61 2.72 4.92-2.72-5.48 5.82z\"/></svg>\n        Messenger\n    </a>\n    <a class=\"sh51-btn sh51-facebook\" data-share=\"facebook\" rel=\"noopener\" target=\"_blank\">\n        <svg viewBox=\"0 0 24 24\"><path d=\"M22 12.06C22 6.5 17.52 2 12 2S2 6.5 2 12.06c0 5 3.66 9.16 8.44 9.94v-7.03H7.9v-2.91h2.54V9.85c0-2.51 1.49-3.9 3.77-3.9 1.09 0 2.24.2 2.24.2v2.46h-1.26c-1.24 0-1.63.77-1.63 1.56v1.87h2.78l-.45 2.91h-2.33V22c4.78-.78 8.44-4.94 8.44-9.94z\"/></svg>\n        Facebook\n    </a>\n    <a class=\"sh51-btn sh51-instagram\" data-share=\"instagram\" rel=\"noopener\">\n        <svg viewBox=\"0 0 24 24\"><path d=\"M12 2.16c3.2 0 3.58.01 4.85.07 3.25.15 4.77 1.69 4.92 4.92.06 1.27.07 1.65.07 4.85s-.01 3.58-.07 4.85c-.15 3.23-1.66 4.77-4.92 4.92-1.27.06-1.64.07-4.85.07s-3.58-.01-4.85-.07c-3.26-.15-4.77-1.7-4.92-4.92-.06-1.27-.07-1.65-.07-4.85s.01-3.58.07-4.85C2.38 3.9 3.9 2.38 7.15 2.23 8.42 2.17 8.8 2.16 12 2.16zm0 5.84a4 4 0 1 0 0 8 4 4 0 0 0 0-8zm0 6.6a2.6 2.6 0 1 1 0-5.2 2.6 2.6 0 0 1 0 5.2zm5.2-6.76a.94.94 0 1 1-1.88 0 .94.94 0 0 1 1.88 0z\"/></svg>\n        Instagram\n    </a>\n    <a class=\"sh51-btn sh51-viber\" data-share=\"viber\" rel=\"noopener\">\n        <svg viewBox=\"0 0 24 24\"><path d=\"M12.03 2C6.93 2 3 5.5 3 10.2c0 2.86 1.5 5.4 3.86 6.98-.13 1.02-.5 2.7-.58 3.09-.1.48.18.47.38.34.15-.1 2.36-1.57 3.32-2.22.66.1 1.34.16 2.05.16 5.1 0 9.03-3.5 9.03-8.35C21 5.5 17.13 2 12.03 2z\"/></svg>\n        Viber\n    </a>\n    <a class=\"sh51-btn sh51-imo\" data-share=\"imo\" rel=\"noopener\">\n        <svg viewBox=\"0 0 24 24\"><path d=\"M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm-5.5 6.5a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm5.5 0a2 2 0 1 1 0 4 2 2 0 0 1 0-4zm5.5 0a2 2 0 1 1 0 4 2 2 0 0 1 0-4z\"/></svg>\n        imo\n    </a>\n</div>\n    </div>\n</div>\n\n<script type=\"application/json\" id=\"extra-invitationConfig\">";
            out += &(json_safe(nb_obj(vec![("referralCode", l.get("referralCode").cloned()), ("referralLink", l.get("referralLink").cloned()), ("copied", Some(json!(t("referral_code_copied"))))])));
            out += "</script>\n<script src=\"/js/views/extra-invitation.js\"></script>\n\n";
            out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
            out += "\n</body></html>\n";
            out
        }
        "registration" => {
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n<div class=\"auth-page\">\n  <div class=\"auth-shell\">\n\n    <div class=\"auth-brand\">\n      <a href=\"/\" class=\"brand-link\" aria-label=\"";
            out += &(esc(get(&l, "siteName")));
            out += "\"><picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--auth\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"";
            out += &(esc(get(&l, "siteName")));
            out += "\" decoding=\"async\"></picture></a>\n    </div>\n\n    <div class=\"auth-card\">\n      <h1 class=\"auth-title\">";
            out += &(te("registration_title"));
            out += "</h1>\n      <p class=\"auth-subtitle\">";
            out += &(te("registration_subtitle"));
            out += "</p>\n\n      ";
            out += &inc(root, &l, lang, stamp, "flash", json!({}));
            out += "\n\n      <form id=\"registerForm\" action=\"/register\" method=\"POST\" novalidate>\n        <input type=\"hidden\" name=\"form_rendered_at\" value=\"";
            out += &(esc(get(&l, "formRenderedAt")));
            out += "\">\n\n        <!-- হানিপট — বট ডিটেকশন (ব্যাকএন্ড এই ফিল্ড চেক করে), পরিবর্তন করা হয়নি -->\n        <div class=\"auth-honeypot\" aria-hidden=\"true\">\n          <label for=\"website\">Website</label>\n          <input type=\"text\" id=\"website\" name=\"website\" tabindex=\"-1\" autocomplete=\"off\">\n        </div>\n\n        <div class=\"auth-field\">\n          <label class=\"auth-label\" for=\"username\">";
            out += &(te("username"));
            out += "</label>\n          <input\n            type=\"text\"\n            id=\"username\"\n            name=\"username\"\n            class=\"auth-input\"\n            placeholder=\"";
            out += &(te("username_placeholder"));
            out += "\"\n            autocomplete=\"username\"\n            autocapitalize=\"none\"\n            spellcheck=\"false\"\n            aria-describedby=\"usernameError\"\n            required>\n          <span class=\"auth-error\" id=\"usernameError\" role=\"alert\"></span>\n        </div>\n\n        <div class=\"auth-field\">\n          <label class=\"auth-label\" for=\"password\">";
            out += &(te("password"));
            out += "</label>\n          <div class=\"auth-input-wrap\">\n            <input\n              type=\"password\"\n              id=\"password\"\n              name=\"password\"\n              class=\"auth-input auth-input--password\"\n              placeholder=\"";
            out += &(te("password_placeholder"));
            out += "\"\n              autocomplete=\"new-password\"\n              aria-describedby=\"passwordHint passwordError\"\n              required>\n            <button\n              type=\"button\"\n              class=\"auth-eye\"\n              data-toggle-password=\"password\"\n              aria-label=\"";
            out += &(te("show_password"));
            out += "\"\n              data-label-show=\"";
            out += &(te("show_password"));
            out += "\"\n              data-label-hide=\"";
            out += &(te("hide_password"));
            out += "\">\n              <span aria-hidden=\"true\">👁️</span>\n            </button>\n          </div>\n          <span class=\"auth-hint\" id=\"passwordHint\">";
            out += &(te("password_hint"));
            out += "</span>\n          <span class=\"auth-error\" id=\"passwordError\" role=\"alert\"></span>\n        </div>\n\n        <div class=\"auth-field\">\n          <label class=\"auth-label\" for=\"confirmPassword\">";
            out += &(te("confirm_password"));
            out += "</label>\n          <div class=\"auth-input-wrap\">\n            <input\n              type=\"password\"\n              id=\"confirmPassword\"\n              name=\"confirmPassword\"\n              class=\"auth-input auth-input--password\"\n              placeholder=\"";
            out += &(te("password_placeholder"));
            out += "\"\n              autocomplete=\"new-password\"\n              aria-describedby=\"confirmError confirmOk\"\n              required>\n            <button\n              type=\"button\"\n              class=\"auth-eye\"\n              data-toggle-password=\"confirmPassword\"\n              aria-label=\"";
            out += &(te("show_password"));
            out += "\"\n              data-label-show=\"";
            out += &(te("show_password"));
            out += "\"\n              data-label-hide=\"";
            out += &(te("hide_password"));
            out += "\">\n              <span aria-hidden=\"true\">👁️</span>\n            </button>\n          </div>\n          <span class=\"auth-ok\" id=\"confirmOk\">✓ ";
            out += &(te("password_match_ok"));
            out += "</span>\n          <span class=\"auth-error\" id=\"confirmError\" role=\"alert\"></span>\n        </div>\n\n        <input type=\"hidden\" name=\"referralCode\" value=\"";
            out += &(esc(&json!(or(get(&l, "ref"), ""))));
            out += "\">\n        ";
            if truthy(get(&l, "ref")) {
            out += "<p class=\"auth-note\" data-ref-code>🎁 ";
            out += &(te("referral_code"));
            out += ": <b>";
            out += &(esc(get(&l, "ref")));
            out += "</b></p>";
            }
            out += "\n\n        ";
            out += &inc(root, &l, lang, stamp, "captcha-field", json!({"captcha": get(&l, "captcha")}));
            out += "\n\n        <button type=\"submit\" id=\"registerSubmitBtn\" class=\"auth-submit\">";
            out += &(te("register"));
            out += "</button>\n\n        <p class=\"auth-note\" id=\"setupLaterNote\">ℹ️ ";
            out += &(te("setup_later_note"));
            out += "</p>\n\n        <p class=\"auth-terms\">\n          ";
            out += &(te("terms_agree_prefix"));
            out += "\n          <a href=\"/terms\">";
            out += &(te("terms_link"));
            out += "</a>\n          ";
            out += &(te("terms_and"));
            out += "\n          <a href=\"/privacy\">";
            out += &(te("privacy_link"));
            out += "</a>";
            out += &(te("terms_agree_suffix"));
            out += "\n        </p>\n\n        ";
            if !truthy(get(&l, "inApp")) {
            out += "\n        <div class=\"auth-divider\">";
            out += &(te("or_divider"));
            out += "</div>\n\n        <a href=\"/auth/google\" class=\"auth-google-btn\">\n          <svg viewBox=\"0 0 48 48\" aria-hidden=\"true\">\n            <path fill=\"#FFC107\" d=\"M43.611,20.083H42V20H24v8h11.303c-1.649,4.657-6.08,8-11.303,8c-6.627,0-12-5.373-12-12s5.373-12,12-12c3.059,0,5.842,1.154,7.961,3.039l5.657-5.657C34.046,6.053,29.268,4,24,4C12.955,4,4,12.955,4,24s8.955,20,20,20s20-8.955,20-20C44,22.659,43.862,21.35,43.611,20.083z\"/>\n            <path fill=\"#FF3D00\" d=\"M6.306,14.691l6.571,4.819C14.655,15.108,18.961,12,24,12c3.059,0,5.842,1.154,7.961,3.039l5.657-5.657C34.046,6.053,29.268,4,24,4C16.318,4,9.656,8.337,6.306,14.691z\"/>\n            <path fill=\"#4CAF50\" d=\"M24,44c5.166,0,9.86-1.977,13.409-5.192l-6.19-5.238C29.211,35.091,26.715,36,24,36c-5.202,0-9.619-3.317-11.283-7.946l-6.522,5.025C9.505,39.556,16.227,44,24,44z\"/>\n            <path fill=\"#1976D2\" d=\"M43.611,20.083H42V20H24v8h11.303c-0.792,2.237-2.231,4.166-4.087,5.571c0.001-0.001,0.002-0.001,0.003-0.002l6.19,5.238C36.971,39.205,44,34,44,24C44,22.659,43.862,21.35,43.611,20.083z\"/>\n          </svg>\n          ";
            out += &(te("continue_with_google"));
            out += "\n        </a>\n        ";
            }
            out += "\n      </form>\n\n      <p class=\"auth-alt\">\n        ";
            out += &(te("already_have_account"));
            out += " <a href=\"/login\">";
            out += &(te("login_now"));
            out += "</a>\n      </p>\n    </div>\n\n    <p class=\"auth-back\">\n      <a href=\"/\">";
            out += &(te("back_to_home"));
            out += "</a>\n    </p>\n\n  </div>\n</div>\n\n<script type=\"application/json\" id=\"registrationConfig\">";
            out += &(json_safe(json!({"errUsernameRequired": t("error_username_required"), "errUsernameFormat": t("error_username_format"), "errPasswordLength": t("error_password_length"), "errPasswordMismatch": t("error_password_mismatch"), "creatingAccount": t("creating_account")})));
            out += "</script>\n<script src=\"/js/views/registration.js\"></script>\n";
            out
        }
        "profile" => {
            let pu = get(&l, "profileUser").clone();
            let pu = &pu;
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz104-1 { border-radius: 24px; padding: 30px 20px; margin-bottom: 20px; text-align: center; position: relative; overflow: hidden; border: 1px solid var(--border-glass); }\n  .dz104-2 { width: 40px; height: 40px; border-radius: 50%; display: flex; align-items: center; justify-content: center; color: var(--text-accent); border: 1px solid var(--border-glass); cursor: pointer; }\n  .dz104-3 { width: 100px; height: 100px; font-size: 3rem; background: var(--grad-primary); box-shadow: 0 0 25px var(--primary-glow); margin: 0 auto; border: 4px solid var(--border-glass); display: flex; align-items: center; justify-content: center; border-radius: 50%; font-weight: 700; }\n  .dz104-4 { margin-top: 25px; padding: 20px; border-radius: 20px; background: var(--bg-surface); border: 1px solid var(--border-glass); }\n  .dz104-5 { color: var(--text-accent); font-weight: 700; font-family: 'Teko',sans-serif; font-size: 2.8rem; line-height: 1; margin-bottom: 5px; }\n  .dz104-6 { padding: 12px 5px; font-size: 0.85rem; flex-direction: column; gap: 6px; border-radius: 15px; }\n  .dz104-7 { padding: 12px 5px; font-size: 0.85rem; color: var(--text-accent); flex-direction: column; gap: 6px; border: 1px solid rgba(245,158,11,0.3); border-radius: 15px; font-weight: 700; }\n  .dz104-8 { padding: 12px 5px; font-size: 0.85rem; color: var(--text-main); flex-direction: column; gap: 6px; border: 1px solid var(--border-glass); border-radius: 15px; }\n  .dz104-9 { margin-bottom: 20px; border-radius: 20px; border: 1px solid var(--border-glass); }\n  .dz104-10 { padding: 18px; display: flex; align-items: center; justify-content: space-between; }\n  .dz104-11 { width: 45px; height: 45px; border-radius: 12px; background: rgba(245, 158, 11, 0.1); display: flex; align-items: center; justify-content: center; color: var(--text-accent); font-size: 1.2rem; }\n  .dz104-12 { color: var(--text-muted); font-size: .75rem; margin-bottom: 2px; }\n  .dz104-13 { font-size: 1.3rem; font-weight: 700; color: var(--text-accent); font-family: 'Teko',sans-serif; letter-spacing: 2px; }\n  .dz104-14 { font-size: .8rem; padding: 8px 16px; color: var(--text-main); border: 1px solid var(--border-glass); border-radius: 10px; }\n  .dz104-15 { font-size: .8rem; padding: 8px 16px; border-radius: 10px; }\n  .dz104-16 { padding: 20px 15px; border-radius: 20px; text-decoration: none; display: flex; flex-direction: column; align-items: center; gap: 10px; border: 1px solid var(--border-glass); }\n  .dz104-17 { width: 50px; height: 50px; border-radius: 15px; background: rgba(139, 92, 246, 0.1); display: flex; align-items: center; justify-content: center; color: var(--text-accent); font-size: 1.4rem; }\n  .dz104-18 { color: var(--text-main); font-size: 0.95rem; font-weight: 600; }\n  .dz104-19 { width: 50px; height: 50px; border-radius: 15px; background: rgba(6, 182, 212, 0.1); display: flex; align-items: center; justify-content: center; color: var(--text-accent); font-size: 1.4rem; }\n  .dz104-20 { width: 50px; height: 50px; border-radius: 15px; background: rgba(245, 158, 11, 0.1); display: flex; align-items: center; justify-content: center; color: var(--text-accent); font-size: 1.4rem; }\n  .dz104-21 { width: 50px; height: 50px; border-radius: 15px; background: rgba(16, 185, 129, 0.1); display: flex; align-items: center; justify-content: center; color: #10b981; font-size: 1.4rem; }\n  .dz104-22 { width: 50px; height: 50px; border-radius: 15px; background: rgba(236, 72, 153, 0.1); display: flex; align-items: center; justify-content: center; color: var(--secondary); font-size: 1.4rem; }\n  .dz104-23 { width: 50px; height: 50px; border-radius: 15px; background: rgba(239, 68, 68, 0.1); display: flex; align-items: center; justify-content: center; color: var(--red-text); font-size: 1.4rem; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im105-1 { padding-top: 15px; }\n  .im105-2 { position: absolute; top: 15px; right: 15px; }\n  .im105-3 { margin-bottom: 15px; display: inline-block; position: relative; }\n  .im105-4 { margin: 0; font-size: 1.6rem; font-weight: 700; }\n  .im105-5 { font-size: .85rem; margin-top: 4px; }\n  .im105-6 { font-size: 0.85rem; margin-bottom: 8px; }\n  .im105-7 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 12px; margin-top: 20px; }\n  .im105-8 { font-size: 1.3rem; }\n  .im105-9 { display: flex; align-items: center; gap: 15px; }\n  .im105-10 { display: flex; gap: 10px; }\n  .im105-11 { display: grid; grid-template-columns: 1fr 1fr; gap: 15px; margin-bottom: 40px; }\n</style>\n\n";
            out += &inc(root, &l, lang, stamp, "navbar", json!({}));
            out += "\n<div class=\"container page im105-1\">\n  ";
            out += &inc(root, &l, lang, stamp, "flash", json!({}));
            out += "\n\n  <!-- Profile Header -->\n  <div class=\"profile-header glass dz104-1\">\n    <div class=\"im105-2\">\n        <button id=\"theme-toggle-profile\" class=\"glass dz104-2\">\n            <i class=\"fas fa-moon\" id=\"theme-icon\"></i>\n        </button>\n    </div>\n\n    <div class=\"avatar-wrapper im105-3\">\n        <div class=\"avatar text-white dz104-3\">\n            ";
            out += &(esc(&json!(text(get(pu, "username")).chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default())));
            out += "\n        </div>\n    </div>\n\n    <h2 class=\"text-main im105-4\">";
            out += &(esc(get(pu, "username")));
            out += "</h2>\n    <p class=\"text-muted im105-5\">";
            out += &(esc(get(pu, "email")));
            out += "</p>\n\n    <div class=\"balance-section glass dz104-4\">\n        <p class=\"text-muted im105-6\">";
            out += &(te("prof_total_balance"));
            out += "</p>\n        <div class=\"dz104-5\">৳ ";
            out += &(esc(get(pu, "coins")));
            out += "</div>\n    </div>\n\n    <!-- Action Buttons -->\n    <div class=\"im105-7\">\n        <a href=\"/payment/deposit\" class=\"btn btn-primary dz104-6\">\n            <i class=\"fas fa-wallet im105-8\"></i>\n            <span>";
            out += &(te("prof_deposit"));
            out += "</span>\n        </a>\n        <a href=\"/payment/withdraw\" class=\"btn glass dz104-7\">\n            <i class=\"fas fa-money-bill-transfer im105-8\"></i>\n            <span>";
            out += &(te("prof_withdraw"));
            out += "</span>\n        </a>\n        <a href=\"/profile/security\" class=\"btn glass dz104-8\">\n            <i class=\"fas fa-credit-card im105-8\"></i>\n            <span>";
            out += &(te("prof_my_cards"));
            out += "</span>\n        </a>\n    </div>\n  </div>\n\n  <!-- Referral Section -->\n  ";
            if truthy(get(pu, "referral_code")) {
            out += "\n  <div class=\"card glass dz104-9\">\n    <div class=\"card-body dz104-10\">\n      <div class=\"im105-9\">\n        <div class=\"dz104-11\">\n            <i class=\"fas fa-users\"></i>\n        </div>\n        <div>\n            <p class=\"dz104-12\">";
            out += &(te("prof_referral_code"));
            out += "</p>\n            <div class=\"dz104-13\">\n              ";
            out += &(esc(get(pu, "referral_code")));
            out += "\n            </div>\n        </div>\n      </div>\n      <div class=\"im105-10\">\n        <button data-ref-action=\"copy\" class=\"btn glass dz104-14\">";
            out += &(te("prof_copy"));
            out += "</button>\n        <button data-ref-action=\"share\" class=\"btn btn-primary dz104-15\">";
            out += &(te("prof_share"));
            out += "</button>\n      </div>\n    </div>\n  </div>\n  ";
            }
            out += "\n\n  <!-- Grid Shortcuts -->\n  <div class=\"im105-11\">\n    <a href=\"/profile/history\" class=\"glass dz104-16\">\n        <div class=\"dz104-17\">\n            <i class=\"fas fa-history\"></i>\n        </div>\n        <span class=\"dz104-18\">";
            out += &(te("hist_betting_record"));
            out += "</span>\n    </a>\n    <a href=\"/payment/history\" class=\"glass dz104-16\">\n        <div class=\"dz104-19\">\n            <i class=\"fas fa-file-invoice-dollar\"></i>\n        </div>\n        <span class=\"dz104-18\">";
            out += &(te("prof_transactions"));
            out += "</span>\n    </a>\n    <a href=\"/leaderboard\" class=\"glass dz104-16\">\n        <div class=\"dz104-20\">\n            <i class=\"fas fa-gift\"></i>\n        </div>\n        <span class=\"dz104-18\">";
            out += &(te("prof_rewards"));
            out += "</span>\n    </a>\n    <a href=\"/profile/security\" class=\"glass dz104-16\">\n        <div class=\"dz104-21\">\n            <i class=\"fas fa-shield-alt\"></i>\n        </div>\n        <span class=\"dz104-18\">";
            out += &(te("prof_security"));
            out += "</span>\n    </a>\n    <a href=\"/chat\" class=\"glass dz104-16\">\n        <div class=\"dz104-22\">\n            <i class=\"fas fa-headset\"></i>\n        </div>\n        <span class=\"dz104-18\">";
            out += &(te("prof_support"));
            out += "</span>\n    </a>\n    <a href=\"/logout\" class=\"glass dz104-16\" data-confirm=\"";
            out += &(te("auth_logout_confirm_body"));
            out += "\" data-confirm-danger data-confirm-ok=\"";
            out += &(te("auth_logout_confirm_button"));
            out += "\">\n        <div class=\"dz104-23\">\n            <i class=\"fas fa-sign-out-alt\"></i>\n        </div>\n        <span class=\"dz104-18\">";
            out += &(te("prof_logout"));
            out += "</span>\n    </a>\n  </div>\n</div>\n\n<script type=\"application/json\" id=\"profileConfig\">";
            out += &(json_safe(nb_obj(vec![("referralCode", pu.get("referral_code").cloned()), ("siteName", l.get("siteName").cloned())])));
            out += "</script>\n<script src=\"/js/views/profile.js\"></script>\n\n";
            out += &inc(root, &l, lang, stamp, "partials-footer", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
            out += "\n</body></html>\n";
            out
        }
        "profile-history" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let h = get(&l, "h").clone();
            let filter = get(&h, "filter").clone();
            let filter = &filter;
            let tabs = get(&h, "tabs").as_array().cloned().unwrap_or_default();
            let by_tab = get(&h, "byTab").clone();
            let by_tab = &by_tab;
            let items = get(&h, "items").as_array().cloned().unwrap_or_default();
            let summary = get(&h, "summary").clone();
            let summary = &summary;
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .bh { max-width: 640px; margin: 0 auto; padding: 12px 12px 190px; }\n  .bh-top { display: flex; align-items: center; gap: 12px; margin-bottom: 10px; }\n  .bh-top a { color: var(--text-main); font-size: 20px; text-decoration: none; min-width: 44px; min-height: 44px; display: inline-flex; align-items: center; }\n  .bh-top h1 { flex: 1; margin: 0; font-size: 18px; font-weight: 800; color: var(--text-main); }\n  .bh-switch { display: inline-flex; align-items: center; min-height: 36px; padding: 0 12px; border-radius: 999px; font-size: 12px; font-weight: 800; text-decoration: none;\n    color: #fff; background: linear-gradient(90deg, #00C48C, #0FA3A3 55%, #0284C7); }\n  .bh-tabs { display: flex; gap: 6px; overflow-x: auto; padding-bottom: 2px; margin-bottom: 10px; -webkit-overflow-scrolling: touch; border-bottom: 1px solid var(--border-glass); }\n  .bh-tab { flex: 0 0 auto; padding: 10px 14px; font-size: 14px; font-weight: 800; color: var(--text-muted, var(--muted)); text-decoration: none; border-bottom: 3px solid transparent; white-space: nowrap; }\n  .bh-tab.is-on { color: var(--text-main); border-bottom-color: #0FA3A3; }\n  .bh-tab small { font-weight: 700; opacity: .7; margin-left: 3px; }\n  .bh-chips { display: flex; gap: 6px; overflow-x: auto; margin-bottom: 8px; }\n  .bh-chip { flex: 0 0 auto; padding: 7px 14px; border-radius: 999px; font-size: 12px; font-weight: 800; text-decoration: none; border: 1px solid var(--border-glass);\n    background: var(--bg-card); color: var(--text-main); }\n  .bh-chip.is-on { background: linear-gradient(90deg, #00C48C, #0FA3A3); color: #fff; border-color: transparent; }\n  .bh-range { display: flex; gap: 6px; align-items: center; margin-bottom: 10px; }\n  .bh-range input { flex: 1; min-width: 0; min-height: 40px; padding: 6px 8px; border-radius: 10px; border: 1px solid var(--border-glass); background: var(--bg-card); color: var(--text-main); }\n  .bh-range button { min-height: 40px; padding: 0 14px; border: 0 !important; border-radius: 10px; font-weight: 800; color: #fff !important; background: linear-gradient(90deg, #00C48C, #0FA3A3) !important; box-shadow: none !important; }\n  .bh-item { padding: 12px 14px; margin-bottom: 8px; border-radius: 14px; border: 1px solid var(--border-glass); background: var(--bg-card); }\n  .bh-row { display: flex; justify-content: space-between; gap: 10px; align-items: baseline; }\n  .bh-title { font-weight: 800; color: var(--text-main); font-size: 14px; overflow-wrap: anywhere; }\n  .bh-sub { font-size: 12px; color: var(--text-muted, var(--muted)); margin-top: 3px; }\n  .bh-st { font-size: 12px; font-weight: 800; white-space: nowrap; }\n  .bh-st.won { color: #10b981; } .bh-st.lost { color: #ef4444; } .bh-st.pending { color: #f59e0b; } .bh-st.void { color: var(--text-muted, var(--muted)); }\n  .bh-amt { font-size: 13px; font-weight: 800; color: var(--text-main); white-space: nowrap; }\n  .bh-amt .up { color: #10b981; } .bh-amt .down { color: #ef4444; }\n  .bh-empty { text-align: center; padding: 48px 12px; color: var(--text-muted, var(--muted)); font-weight: 700; }\n  .bh-sum { position: fixed; left: 0; right: 0; bottom: calc(64px + env(safe-area-inset-bottom, 0px)); z-index: 20; }\n  .bh-sum-in { max-width: 640px; margin: 0 auto; display: grid; grid-template-columns: 1fr 1fr; gap: 6px 14px; padding: 10px 16px; border-top: 1px solid var(--border-glass);\n    background: var(--bg-card); box-shadow: 0 -6px 18px rgba(0,0,0,.18); }\n  .bh-sum-in div { font-size: 12px; color: var(--text-muted, var(--muted)); }\n  .bh-sum-in b { display: block; font-size: 15px; color: #10b981; font-variant-numeric: tabular-nums; }\n  .bh-sum-in b.neg { color: #ef4444; }\n  .bh-table { width: 100%; border-collapse: collapse; margin-top: 6px; font-size: 13px; }\n  .bh-table th, .bh-table td { padding: 10px 6px; border-bottom: 1px solid var(--border-glass); text-align: right; color: var(--text-main); }\n  .bh-table th:first-child, .bh-table td:first-child { text-align: left; }\n  .bh-table th { font-size: 12px; color: var(--text-muted, var(--muted)); font-weight: 700; }\n  .bh-table tr.total td { font-weight: 900; }\n  .bh-table a { color: #0FA3A3; font-weight: 800; text-decoration: none; }\n  .bh-table .up { color: #10b981; } .bh-table .down { color: #ef4444; }\n</style>\n\n<div class=\"container bh\">\n  <div class=\"bh-top\">\n    <a href=\"/profile\" data-back aria-label=\"back\"><i class=\"fas fa-chevron-left\"></i></a>\n    <h1>";
            out += &(esc(&json!(if get(&l, "page").as_str() == Some("stats") { t("st_title") } else { t("hist_betting_record") })));
            out += "</h1>\n    ";
            if get(&l, "page").as_str() == Some("stats") {
            out += "\n      <a class=\"bh-switch\" href=\"";
            out += &(esc(&json!(js_replace(&nb_q(&l, filter, &json!({})), "/profile/stats", "/profile/history"))));
            out += "\">";
            out += &(te("hist_betting_record"));
            out += "</a>\n    ";
            } else {
            out += "\n      <a class=\"bh-switch\" href=\"";
            out += &(esc(&json!(js_replace(&nb_q(&l, filter, &json!({})), "/profile/history", "/profile/stats"))));
            out += "\">";
            out += &(te("st_title"));
            out += "</a>\n    ";
            }
            out += "\n  </div>\n\n  ";
            out += &inc(root, &l, lang, stamp, "flash", json!({}));
            out += "\n\n  <nav class=\"bh-tabs\" aria-label=\"";
            out += &(te("bh_categories"));
            out += "\">\n    ";
            for k in &tabs { let k = text(k);
            out += "\n      <a class=\"bh-tab";
            out += &(if get(filter, "tab").as_str() == Some(k.as_str()) { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"tab": if k == "all" { "".to_string() } else { k.clone() }})))));
            out += "\"";
            out += &(if get(filter, "tab").as_str() == Some(k.as_str()) { " aria-current=\"page\"".to_string() } else { String::new() });
            out += ">";
            out += &(esc(&json!(t(&format!("bh_tab_{k}")))));
            if truthy(get(get(by_tab, &k), "n")) {
            out += "<small>";
            out += &(esc(get(get(by_tab, &k), "n")));
            out += "</small>";
            }
            out += "</a>\n    ";
            }
            out += "\n  </nav>\n\n  <div class=\"bh-chips\">\n    <a class=\"bh-chip";
            out += &(if get(filter, "quick").as_str() == Some("today") { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"quick": "today", "from": "", "to": "", "all": ""})))));
            out += "\">";
            out += &(te("hist_today"));
            out += "</a>\n    <a class=\"bh-chip";
            out += &(if get(filter, "quick").as_str() == Some("yesterday") { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"quick": "yesterday", "from": "", "to": "", "all": ""})))));
            out += "\">";
            out += &(te("hist_yesterday"));
            out += "</a>\n    <a class=\"bh-chip";
            out += &(if get(filter, "quick").as_str() == Some("7days") { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"quick": "7days", "from": "", "to": "", "all": ""})))));
            out += "\">";
            out += &(te("hist_7days"));
            out += "</a>\n    <a class=\"bh-chip";
            out += &(if get(filter, "quick").as_str() == Some("30days") { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"quick": "30days", "from": "", "to": "", "all": ""})))));
            out += "\">";
            out += &(te("bh_30days"));
            out += "</a>\n    <a class=\"bh-chip";
            out += &(if get(filter, "quick").as_str() == Some("all") { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"quick": "", "from": "", "to": "", "all": "1"})))));
            out += "\">";
            out += &(te("hist_all"));
            out += "</a>\n  </div>\n\n  ";
            if get(&l, "page").as_str() == Some("stats") {
            out += "<form class=\"bh-range\" method=\"GET\" action=\"/profile/stats\">";
            } else {
            out += "<form class=\"bh-range\" method=\"GET\" action=\"/profile/history\">";
            }
            out += "\n    ";
            if get(filter, "tab").as_str() != Some("all") {
            out += "<input type=\"hidden\" name=\"tab\" value=\"";
            out += &(esc(get(filter, "tab")));
            out += "\">";
            }
            out += "\n    ";
            if truthy(get(filter, "status")) {
            out += "<input type=\"hidden\" name=\"status\" value=\"";
            out += &(esc(get(filter, "status")));
            out += "\">";
            }
            out += "\n    <input type=\"date\" name=\"from\" value=\"";
            out += &(esc(&json!(if get(filter, "quick").as_str() == Some("all") { String::new() } else { text(get(filter, "from")) })));
            out += "\" aria-label=\"";
            out += &(te("hist_from"));
            out += "\">\n    <input type=\"date\" name=\"to\" value=\"";
            out += &(esc(&json!(if get(filter, "quick").as_str() == Some("all") { String::new() } else { text(get(filter, "to")) })));
            out += "\" aria-label=\"";
            out += &(te("bh_to"));
            out += "\">\n    <button type=\"submit\">";
            out += &(te("hist_filter"));
            out += "</button>\n  </form>\n\n  ";
            if get(&l, "page").as_str() == Some("stats") {
            out += "\n    <table class=\"bh-table\">\n      <thead><tr><th>";
            out += &(te("bh_category"));
            out += "</th><th>";
            out += &(te("bh_bet_amount"));
            out += "</th><th>";
            out += &(te("bh_valid_bet"));
            out += "</th><th>";
            out += &(te("bh_win"));
            out += "</th><th>";
            out += &(te("bh_pnl"));
            out += "</th></tr></thead>\n      <tbody>\n        ";
            for k in tabs.iter().map(text).filter(|k| k != "all") { let s = get(by_tab, &k).clone(); let s = &s;
            out += "\n          <tr><td><a href=\"";
            out += &(esc(&json!(js_replace(&nb_q(&l, filter, &json!({"tab": k.clone()})), "/profile/stats", "/profile/history"))));
            out += "\">";
            out += &(esc(&json!(t(&format!("bh_tab_{k}")))));
            out += "</a></td><td>";
            out += &(esc(&json!(nb_money2(s.get("stake"), en))));
            out += "</td><td>";
            out += &(esc(&json!(nb_money2(s.get("valid"), en))));
            out += "</td><td>";
            out += &(esc(&json!(nb_money2(s.get("win"), en))));
            out += "</td>\n            <td class=\"";
            out += &(if js_num(s.get("pnl")) > 0.0 { "up".to_string() } else if js_num(s.get("pnl")) < 0.0 { "down".to_string() } else { String::new() });
            out += "\">";
            out += &(if js_num(s.get("pnl")) > 0.0 { "+".to_string() } else { String::new() });
            out += &(esc(&json!(nb_money2(s.get("pnl"), en))));
            out += "</td></tr>\n        ";
            }
            out += "\n        ";
            let a = get(by_tab, "all").clone(); let a = &a;
            out += "\n        <tr class=\"total\" data-count=\"";
            out += &(esc(get(a, "n")));
            out += "\"><td>";
            out += &(te("bh_tab_all"));
            out += "</td><td>";
            out += &(esc(&json!(nb_money2(a.get("stake"), en))));
            out += "</td><td>";
            out += &(esc(&json!(nb_money2(a.get("valid"), en))));
            out += "</td><td>";
            out += &(esc(&json!(nb_money2(a.get("win"), en))));
            out += "</td>\n          <td class=\"";
            out += &(if js_num(a.get("pnl")) > 0.0 { "up".to_string() } else if js_num(a.get("pnl")) < 0.0 { "down".to_string() } else { String::new() });
            out += "\">";
            out += &(if js_num(a.get("pnl")) > 0.0 { "+".to_string() } else { String::new() });
            out += &(esc(&json!(nb_money2(a.get("pnl"), en))));
            out += "</td></tr>\n      </tbody>\n    </table>\n  ";
            } else {
            out += "\n    <div class=\"bh-chips\">\n      <a class=\"bh-chip";
            out += &(if !truthy(get(filter, "status")) { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"status": ""})))));
            out += "\">";
            out += &(te("bh_tab_all"));
            out += "</a>\n      ";
            for s in ["won", "lost", "pending", "void"] {
            out += "\n        <a class=\"bh-chip";
            out += &(if get(filter, "status").as_str() == Some(s) { " is-on".to_string() } else { String::new() });
            out += "\" href=\"";
            out += &(esc(&json!(nb_q(&l, filter, &json!({"status": s})))));
            out += "\">";
            out += &(esc(&json!(nb_st_label(s, &t))));
            out += "</a>\n      ";
            }
            out += "\n    </div>\n\n    ";
            if !items.is_empty() {
            out += "\n      ";
            for b in &items { let net = if matches!(get(b, "status").as_str(), Some("won") | Some("lost")) { js_num(b.get("win")) - js_num(b.get("stake")) } else { 0.0 };
            out += "\n        <div class=\"bh-item\">\n          <div class=\"bh-row\">\n            <div class=\"bh-title\">";
            out += &(esc(&json!(if truthy(get(b, "title")) { text(get(b, "title")) } else { t(&format!("bh_tab_{}", text(get(b, "tab")))) })));
            out += "</div>\n            <div class=\"bh-st ";
            out += &(esc(get(b, "status")));
            out += "\">";
            out += &(esc(&json!(nb_st_label(&text(get(b, "status")), &t))));
            out += "</div>\n          </div>\n          <div class=\"bh-row\">\n            <div class=\"bh-sub\">";
            out += &(esc(&json!(t(&format!("bh_tab_{}", text(get(b, "tab")))))));
            if truthy(get(b, "detail")) {
            out += " · ";
            out += &(esc(get(b, "detail")));
            }
            out += " · ";
            out += &(esc(&json!(locale_date(b.get("at"), en))));
            out += "</div>\n            <div class=\"bh-amt\">৳";
            out += &(esc(&json!(nb_money2(b.get("stake"), en))));
            if matches!(get(b, "status").as_str(), Some("won") | Some("lost")) {
            out += " <span class=\"";
            out += &(if net >= 0.0 { "up".to_string() } else { "down".to_string() });
            out += "\">";
            out += &(if net >= 0.0 { "+".to_string() } else { String::new() });
            out += &(esc(&json!(nb_money2(Some(&json!(net)), en))));
            out += "</span>";
            }
            out += "</div>\n          </div>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"bh-empty\">";
            out += &(te("bh_no_data"));
            out += "</div>\n    ";
            }
            out += "\n  ";
            }
            out += "\n</div>\n\n<div class=\"bh-sum\" role=\"region\" aria-label=\"";
            out += &(te("bh_summary"));
            out += "\">\n  <div class=\"bh-sum-in\">\n    <div>";
            out += &(te("bh_bet_amount"));
            out += "<b>";
            out += &(esc(&json!(nb_money2(summary.get("stake"), en))));
            out += "</b></div>\n    <div>";
            out += &(te("bh_valid_bet"));
            out += "<b>";
            out += &(esc(&json!(nb_money2(summary.get("valid"), en))));
            out += "</b></div>\n    <div>";
            out += &(te("bh_win"));
            out += "<b>";
            out += &(esc(&json!(nb_money2(summary.get("win"), en))));
            out += "</b></div>\n    <div>";
            out += &(te("bh_pnl"));
            out += "<b class=\"";
            out += &(if js_num(summary.get("pnl")) < 0.0 { "neg".to_string() } else { String::new() });
            out += "\">";
            out += &(if js_num(summary.get("pnl")) > 0.0 { "+".to_string() } else { String::new() });
            out += &(esc(&json!(nb_money2(summary.get("pnl"), en))));
            out += "</b></div>\n  </div>\n</div>\n\n";
            out += &inc(root, &l, lang, stamp, "navbar", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
            out += "\n</body></html>\n";
            out
        }
        "index" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let casino = get(&l, "casino").clone();
            let casino = &casino;
            let filter = get(casino, "filters").clone();
            let filter = &filter;
            let filtered = truthy(get(casino, "filtered"));
            let tabs = get(casino, "tabs").as_array().cloned().unwrap_or_default();
            let brands = get(casino, "brands").as_array().cloned().unwrap_or_default();
            let grid = get(casino, "grid").clone();
            let grid = &grid;
            let grid_games = get(grid, "games").as_array().cloned().unwrap_or_default();
            let grid_page = js_num(grid.get("page"));
            let lobby_only = matches!(get(filter, "tab").as_str(), Some("sports") | Some("esports")) && !truthy(get(filter, "q")) && grid_games.len() == 1;
            let mut out = String::new();
            out += &inc(root, &l, lang, stamp, "head", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "navbar", json!({}));
            out += "\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .sp26-1.sp26-1 { display: none; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz48-1 { flex: 1; overflow: hidden; }\n  .dz48-2 { font-size: 12px; color: var(--text-muted); white-space: nowrap; animation: marquee-text 18s linear infinite; }\n  .dz48-3 { font-family: 'Teko', sans-serif; font-size: 30px; color: var(--gold-hover); line-height: 1.1; margin: 8px 0 3px 0; text-transform: uppercase; }\n  .dz48-4 { font-size: 11px; color: var(--text-muted); margin-bottom: 10px; font-weight: 500; }\n  .dz48-5 { background: var(--grad-gold); color: #000; font-weight: 800; font-size: 11px; border-radius: 20px; padding: 7px 18px; }\n  .dz48-6 { font-size: 9px; margin-left: 4px; }\n  .dz48-7 { display: flex; align-items: center; justify-content: flex-end; gap: 8px; padding: 0 12px 10px; }\n  .dz48-8 { font-size: 11px; color: var(--text-muted); margin-right: 2px; }\n  .dz48-9 { padding: 0 12px 15px 12px; }\n  .dz48-10 { position: relative; }\n  .dz48-11 { padding-right: 45px; border-radius: 30px; background: rgba(255,255,255,0.04); border-color: rgba(201, 162, 39,0.2); }\n  .dz48-12 { position: absolute; right: 18px; top: 50%; transform: translateY(-50%); color: var(--text-muted); }\n  /* জ্যাকপট ব্যানার: কন্টেইনারের আকার অপরিবর্তিত রেখে ভিডিও পুরো খালি জায়গা ভরাট করবে */\n  .mega-jackpot .jackpot-container { isolation: isolate; }\n  .mega-jackpot .jackpot-text { position: relative; z-index: 2; flex: 0 0 auto; }\n  .mega-jackpot .jackpot-girl { position: relative; flex: 1 1 0; min-width: 0; align-self: stretch; margin: -18px -20px -18px 0; overflow: hidden; z-index: 1; }\n  .mega-jackpot .jackpot-girl .dz48-13 { position: absolute; inset: 0; width: 100%; height: 100%; max-width: none; border-radius: 0; display: block; object-fit: cover; object-position: center; }\n@keyframes livedot {\n  0%, 100% { opacity: 1; transform: scale(1); }\n  50% { opacity: 0.3; transform: scale(1.4); }\n}\n@keyframes marquee-text { 0%{transform:translateX(100%)} 100%{transform:translateX(-100%)} }\n\n/* এই সেকশনের সব var(--fa-gold*)/var(--fa-*) রেফারেন্স নিচের গ্লোবাল থিম টোকেনে\n   (public/css/style.css) সরাসরি পয়েন্ট করা হয়েছে, যাতে body.light-mode টগলে হোমপেজের\n   হিরো ব্যাজ/ক্যাটাগরি/প্রোভাইডার বাটন ইত্যাদিও বাকি সাইটের মতো থিম-অ্যাওয়্যার থাকে। */\n\n.promo-banner {\n  background: linear-gradient(135deg, #1C1E22 0%, #0F1012 100%);\n  border: 1px solid rgba(201, 162, 39, 0.3);\n  border-left: none;\n  border-right: none;\n  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);\n  border-radius: 0;\n  overflow: hidden;\n  position: relative;\n  margin: 0 0 12px 0;\n}\n\n.promo-banner-content {\n  background: linear-gradient(90deg, rgba(0,0,0,0.85) 0%, rgba(0,0,0,0.4) 100%);\n  padding: 16px 14px;\n  min-height: 130px;\n  display: flex;\n  flex-direction: column;\n  justify-content: center;\n  z-index: 2;\n  position: relative;\n}\n\n.promo-banner-badge {\n  background: var(--grad-gold);\n  color: #000;\n  font-size: 10px;\n  font-weight: 900;\n  padding: 4px 10px;\n  border-radius: 20px;\n  align-self: flex-start;\n  text-transform: uppercase;\n  letter-spacing: 1px;\n  box-shadow: 0 0 10px rgba(201, 162, 39, 0.5);\n}\n\n/* Shortcuts Menu Bar */\n.shortcut-bar {\n  display: grid;\n  grid-template-columns: repeat(4, 1fr);\n  gap: 4px;\n  margin: 0 0 12px 0;\n  background: var(--bg-card);\n  border-top: 1px solid var(--border-glass);\n  border-bottom: 1px solid var(--border-glass);\n  border-radius: 0;\n  padding: 7px 0;\n}\n\n.shortcut-item {\n  display: flex;\n  flex-direction: column;\n  align-items: center;\n  text-decoration: none;\n  transition: transform 0.15s ease, opacity 0.15s ease;\n  padding: 0;\n  border-radius: 0;\n  background: transparent;\n  border: none;\n}\n\n.shortcut-item:hover {\n  transform: translateY(-1px);\n  opacity: 0.85;\n}\n\n.shortcut-icon-wrapper {\n  width: auto;\n  height: auto;\n  border-radius: 0;\n  background: none;\n  display: flex;\n  align-items: center;\n  justify-content: center;\n  font-size: 18px;\n  color: var(--text-accent);\n  margin-bottom: 3px;\n  box-shadow: none;\n}\n\n.shortcut-label {\n  font-size: 10px;\n  font-weight: 500;\n  color: var(--text-main);\n  text-align: center;\n  letter-spacing: 0.1px;\n}\n\n/* Horizontal Navigation Tabs */\n.horizontal-nav-container {\n  display: flex;\n  overflow-x: auto;\n  gap: 10px;\n  padding: 5px 12px 15px 12px;\n  scrollbar-width: none;\n}\n.horizontal-nav-container::-webkit-scrollbar {\n  display: none;\n}\n\n.nav-tab-item {\n  flex: 0 0 auto;\n  padding: 10px 20px;\n  border-radius: 30px;\n  background: var(--bg-card);\n  border: 1px solid var(--border-glass);\n  color: var(--text-muted);\n  font-weight: 600;\n  font-size: 13px;\n  cursor: pointer;\n  display: flex;\n  align-items: center;\n  gap: 8px;\n  transition: all 0.3s ease;\n}\n\n.nav-tab-item.active {\n  background: var(--grad-gold);\n  color: var(--text-inverse) !important;\n  border-color: transparent;\n  font-weight: 700;\n  box-shadow: 0 4px 15px rgba(201, 162, 39, 0.4);\n}\n\n.nav-tab-item.active i {\n  color: var(--text-inverse);\n}\n\n.game-grid-premium {\n  display: grid;\n  grid-template-columns: repeat(3, 1fr);\n  gap: 12px;\n  padding: 0 12px;\n}\n\n/* এখনো চালু হয়নি এমন গেম — দেখা যায়, কিন্তু খেলা যায় না।\n   সার্ভারে লজিক নেই বলে ক্লিক নিষ্ক্রিয়; ব্যাজে \"শীঘ্রই\" লেখা থাকে। */\n.game-card-soon { opacity: .55; cursor: not-allowed; filter: grayscale(.6); }\n.game-card-soon:hover { transform: none; }\n.badge-soon { background: #6b7280; color: #fff; }\n\n.game-card-premium {\n  background: var(--grad-surface);\n  background-color: var(--bg-card);\n  border: 1px solid var(--border-glass);\n  border-radius: 16px;\n  overflow: hidden;\n  position: relative;\n  text-decoration: none;\n  display: flex;\n  flex-direction: column;\n  transition: transform 0.2s, border-color 0.2s;\n}\n\n.game-card-premium:hover {\n  transform: scale(1.02);\n  border-color: var(--gold);\n}\n\n.game-thumb-wrapper {\n  aspect-ratio: 16/10;\n  background: var(--bg-card);\n  display: flex;\n  align-items: center;\n  justify-content: center;\n  font-size: 44px;\n  position: relative;\n  border-bottom: 1px solid var(--border-glass);\n}\n\n.game-info-premium {\n  padding: 10px 12px;\n  display: flex;\n  flex-direction: column;\n  gap: 2px;\n}\n\n.game-title-premium {\n  font-size: 13px;\n  font-weight: 700;\n  color: var(--text-main);\n  white-space: nowrap;\n  overflow: hidden;\n  text-overflow: ellipsis;\n}\n\n.game-provider-premium {\n  font-size: 10px;\n  font-weight: 600;\n  color: var(--text-accent);\n  text-transform: uppercase;\n  letter-spacing: 0.5px;\n}\n\n.game-badge-premium {\n  position: absolute;\n  top: 8px;\n  right: 8px;\n  padding: 3px 8px 3px 6px;\n  border-radius: 6px;\n  font-size: 8px;\n  font-weight: 800;\n  color: #1a1200;\n  text-transform: uppercase;\n  letter-spacing: 0.3px;\n  display: inline-flex;\n  align-items: center;\n  gap: 3px;\n  background: var(--grad-gold);\n  box-shadow: 0 2px 8px rgba(201, 162, 39,0.45);\n}\n.game-badge-premium.badge-new { background: linear-gradient(135deg, #34d399 0%, var(--primary) 100%); color: var(--text-inverse); box-shadow: 0 2px 8px var(--primary-glow); }\n.game-badge-premium.badge-hot::before { content: \"\\f06d\"; font-family: \"Font Awesome 6 Free\"; font-weight: 900; font-size: 7px; }\n.game-badge-premium.badge-new::before { content: \"\\f005\"; font-family: \"Font Awesome 6 Free\"; font-weight: 900; font-size: 7px; }\n\n.marquee-container-premium {\n  background: rgba(201, 162, 39, 0.08);\n  border: 1px solid rgba(201, 162, 39, 0.2);\n  border-radius: 8px;\n  margin: 10px 12px;\n  padding: 8px 12px;\n  display: flex;\n  align-items: center;\n  gap: 10px;\n}\n\n.marquee-label-premium {\n  color: var(--text-accent);\n  font-size: 11px;\n  font-weight: 800;\n  display: flex;\n  align-items: center;\n  gap: 4px;\n  white-space: nowrap;\n}\n\n/* ===== Golden Shimmer / Glow — Welcome Banner + Jackpot (dark & light mode) ===== */\n@keyframes goldShimmerSweep {\n  0%   { transform: translateX(-150%) skewX(-20deg); }\n  100% { transform: translateX(250%) skewX(-20deg); }\n}\n@keyframes goldGlowPulse {\n  0%, 100% { text-shadow: 0 0 8px rgba(255,215,0,0.35), 0 0 18px rgba(201, 162, 39,0.25), 0 2px 4px rgba(0,0,0,0.6); }\n  50%      { text-shadow: 0 0 16px rgba(255,215,0,0.65), 0 0 32px rgba(201, 162, 39,0.5), 0 2px 4px rgba(0,0,0,0.6); }\n}\n\n.promo-banner {\n  background:\n    radial-gradient(circle at 15% 15%, rgba(255,215,0,0.16) 0%, transparent 45%),\n    radial-gradient(circle at 90% 85%, rgba(201, 162, 39,0.14) 0%, transparent 50%),\n    linear-gradient(135deg, #1C1E22 0%, #0F1012 100%) !important;\n  border: 1px solid rgba(201, 162, 39, 0.4) !important;\n  box-shadow: 0 4px 25px rgba(0,0,0,0.5), inset 0 0 25px rgba(201, 162, 39,0.08) !important;\n}\n\n.promo-banner::after {\n  content: \"\";\n  position: absolute;\n  top: 0; left: 0;\n  width: 55%; height: 100%;\n  background: linear-gradient(100deg, transparent 0%, rgba(255,235,160,0.16) 45%, rgba(255,215,0,0.3) 50%, rgba(255,235,160,0.16) 55%, transparent 100%);\n  animation: goldShimmerSweep 5s ease-in-out infinite;\n  pointer-events: none;\n  z-index: 1;\n}\n\n.promo-banner-title {\n  animation: goldGlowPulse 3s ease-in-out infinite;\n}\n\n.jackpot-board {\n  background:\n    radial-gradient(circle at center, rgba(255,215,0,0.10) 0%, transparent 60%),\n    radial-gradient(circle at center, #1F2226 0%, #0D0E10 100%) !important;\n}\n\n.jackpot-board::before {\n  content: \"\";\n  position: absolute;\n  inset: 0;\n  background: linear-gradient(100deg, transparent 0%, rgba(255,235,160,0.09) 45%, rgba(255,215,0,0.18) 50%, rgba(255,235,160,0.09) 55%, transparent 100%);\n  animation: goldShimmerSweep 6s ease-in-out infinite;\n  pointer-events: none;\n  z-index: 1;\n}\n\n.jackpot-title, #jp-num {\n  animation: goldGlowPulse 3s ease-in-out infinite;\n  position: relative;\n  z-index: 2;\n}\n\n.promo-banner-content, .promo-banner > div:last-child {\n  position: relative;\n  z-index: 2;\n}\n\n/* Light mode: keep the same rich dark gold card, but frame it so it visibly floats off a white page */\nbody.light-mode .promo-banner {\n  border: 1.5px solid var(--gold) !important;\n  box-shadow: 0 10px 30px rgba(201, 162, 39,0.3), 0 2px 10px rgba(0,0,0,0.12) !important;\n}\n</style>\n\n<!-- HERO SECTION সরানো হয়েছে (ইউজারের অনুরোধে) —\n     বড় প্রোমোশনাল হেডলাইন ব্যানার এবং\n     তার CTA/স্ট্যাট ব্লকসহ সম্পূর্ণ সেকশনটা বাদ দেওয়া হয়েছে। সংশ্লিষ্ট .hero-* CSS\n     শুধু এই সেকশনেই ব্যবহৃত হতো, তাই সেটাও একসাথে সরানো হলো। -->\n\n<!-- ===== টিকার বার (bk666-স্টাইল), হেডার/নেভবারের ঠিক নিচে =====\n     পুরনো স্ট্যাটিক মার্কি (t.home_marquee) সরিয়ে partials/announcements.ejs-এর\n     ডায়নামিক 'scrolling' টিকার ব্যবহার করা হলো, যাতে একই জায়গায় দুটো টিকার\n     না দেখায় এবং অ্যাডমিন প্যানেল থেকে তৈরি নোটিশ এখানে রিয়েল-টাইমে আসে। -->\n";
            out += &inc(root, &l, lang, stamp, "partials-announcements", json!({}));
            out += "\n\n";
            out += "\n\n<!-- ===== মূল ন্যাভিগেশন: ক্যাসিনো, লাইভ ক্যাসিনো, ক্রিকেট, স্পোর্টস, তারপর বাকি ট্যাব ===== -->\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .home-top { padding: 0 12px; }\n  /* ক্যাটাগরি সারি: ফোনে একসাথে ৫টা, সমান মাপে; খোপ শুধু চালুটার। বাকিগুলো ডানের তীরে বা টেনে আসে */\n  .main-cat-wrap { position: relative; }\n  .main-cat-nav.main-cat-nav {\n    display: flex; gap: 4px; padding: 10px 34px 12px 12px; scroll-padding-left: 12px;\n    overflow-x: auto; scroll-snap-type: x proximity; scrollbar-width: none; -webkit-overflow-scrolling: touch;\n  }\n  .main-cat-nav::-webkit-scrollbar { display: none; }\n  .main-cat-nav.main-cat-nav .main-cat-item {\n    flex: 0 0 calc((100vw - 62px) / 5); min-width: 0; min-height: 84px; scroll-snap-align: start;\n    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 7px;\n    padding: 8px 2px; border-radius: 14px; text-decoration: none;\n    font-size: 13px; font-weight: 700; line-height: 1.2; text-align: center; white-space: nowrap;\n  }\n  .main-cat-item i { font-size: 30px; }\n  .main-cat-item .main-cat-img { display: block; width: 42px; height: 42px; object-fit: contain; flex: 0 0 auto; }\n  button.main-cat-next#mainCatNext {\n    position: absolute; right: 6px; top: 50%; width: 26px; height: 26px; min-width: 0; min-height: 0; margin: -13px 0 0; padding: 0;\n    border: 0; border-radius: 50%; background: rgba(120,125,145,.85) !important; box-shadow: none !important; color: #fff; font-size: 11px; line-height: 26px; cursor: pointer;\n  }\n  button.main-cat-next#mainCatNext[hidden] { display: none; }\n  @media (min-width: 768px) {\n    .main-cat-nav.main-cat-nav { flex-wrap: wrap; justify-content: center; overflow-x: visible; padding-right: 12px; }\n    .main-cat-nav.main-cat-nav .main-cat-item { flex: 0 0 104px; }\n    button.main-cat-next#mainCatNext { display: none; }\n  }\n</style>\n";
            out += &inc(root, &l, lang, stamp, "flash", json!({}));
            out += "\n\n<!-- ===== হোম ক্রম: ওয়েলকাম ব্যানার → ডিপোজিট/উইথড্র/পুরস্কার/রিবেট → গেম সার্চ → মূল ক্যাটাগরি (শুধু জায়গা বদল; মার্কআপ/লজিক অপরিবর্তিত) ===== -->\n<div class=\"home-top\">\n    <!-- (১) প্রোমো ব্যানার স্লাইডার: ১০টা ব্যানার, প্রতি ৩ সেকেন্ডে অটো-স্লাইড; ক্লিক করলে /promotions পেজে যায়, সেখানে সব শর্তসহ বড় ছবি (promo-N.jpg)।\n         আগের DB-ব্যানার ও স্ট্যাটিক ওয়েলকাম ব্যানার এখান থেকে সরিয়ে হাইড করা হয়েছে (git history-তে আছে)। -->\n    ";
            out += "\n    ";
            if !truthy(get(&l, "isAgentUser")) {
            out += "\n    <div class=\"ps-slider\" id=\"promoSlider\" role=\"region\" aria-label=\"";
            out += &(te("ps_region_label"));
            out += "\" aria-roledescription=\"carousel\">\n      <div class=\"ps-track\">\n        ";
            for pi in 1..=10 {
            out += "\n        <a class=\"ps-slide\" href=\"/promotions#promo-";
            out += &(esc(&json!(pi)));
            out += "\" aria-label=\"";
            out += &(esc(&json!(js_replace(&t("ps_slide_label"), "{n}", &pi.to_string()))));
            out += "\">\n          <img src=\"/images/promo-banners/banner-";
            out += &(esc(&json!(pi)));
            out += "-";
            out += &(if en { "en".to_string() } else { "bn".to_string() });
            out += ".webp\" alt=\"";
            out += &(esc(&json!(t(&format!("pp_banner_{pi}")))));
            out += "\" ";
            out += &(if pi == 1 { "loading=\"eager\" fetchpriority=\"high\"".to_string() } else { "loading=\"lazy\"".to_string() });
            out += " decoding=\"async\" width=\"1200\" height=\"446\" draggable=\"false\">\n        </a>\n        ";
            }
            out += "\n      </div>\n      <div class=\"ps-dots\" aria-hidden=\"true\">\n        ";
            for pd in 0..10 {
            out += "<span class=\"ps-dot";
            out += &(if pd == 0 { " active".to_string() } else { String::new() });
            out += "\"></span>";
            }
            out += "\n      </div>\n    </div>\n    <style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n      /* ফুল-উইডথ ব্যানার (home-top-এর ১২px প্যাডিং বাতিল করে এজ-টু-এজ) */\n      .ps-slider { position: relative; overflow: hidden; margin: 0 -12px; background: #111; border-radius: 0; touch-action: pan-y; }\n      .ps-track { display: flex; transition: transform .55s ease; will-change: transform; }\n      .ps-slide { flex: 0 0 100%; display: block; width: 100%; }\n      .ps-slide img { display: block; width: 100%; height: auto; aspect-ratio: 1200 / 446; object-fit: cover; user-select: none; -webkit-user-drag: none; }\n            .ps-dots { position: absolute; left: 0; right: 0; bottom: 6px; display: flex; justify-content: center; align-items: center; gap: 5px; pointer-events: none; }\n            .ps-dot { display: block; pointer-events: auto; width: 6px; height: 6px; border-radius: 3px; background: rgba(255,255,255,.55); cursor: pointer; transition: width .3s, background .3s; }\n            .ps-dot.active { width: 16px; background: #fff; }\n      @media (prefers-reduced-motion: reduce) { .ps-track { transition: none; } }\n    </style>\n    <script nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\" src=\"/js/promo-slider.js\" defer></script>\n    ";
            }
            out += "\n    ";
            out += "\n</div>\n\n<!-- ===== Deposit, Withdrawal, Reward, Rebate Highlighted Shortcuts (শুধু আসল হোম; ফিল্টার/ট্যাব/প্রোভাইডার পেজে নয়) ===== -->\n";
            if !filtered && !truthy(get(&l, "isAgentUser")) {
            out += "\n<div class=\"shortcut-bar\">\n  <a href=\"/payment/deposit\" class=\"shortcut-item\">\n    <div class=\"shortcut-icon-wrapper\">\n      <i class=\"fas fa-wallet\"></i>\n    </div>\n    <div class=\"shortcut-label\">";
            out += &(te("deposit"));
            out += "</div>\n  </a>\n  <a href=\"/payment/withdraw\" class=\"shortcut-item\">\n    <div class=\"shortcut-icon-wrapper\">\n      <i class=\"fas fa-hand-holding-dollar\"></i>\n    </div>\n    <div class=\"shortcut-label\">";
            out += &(te("withdrawal"));
            out += "</div>\n  </a>\n  <a href=\"/profile/rewards\" class=\"shortcut-item\">\n    <div class=\"shortcut-icon-wrapper\">\n      <i class=\"fas fa-trophy\"></i>\n    </div>\n    <div class=\"shortcut-label\">";
            out += &(te("reward"));
            out += "</div>\n  </a>\n  ";
            out += "\n  <a href=\"/profile/cashback\" class=\"shortcut-item\" data-rm2=\"cashback\"";
            out += &(if truthy(get(&l, "user")) { String::new() } else { " data-login=\"1\"".to_string() });
            out += ">\n    <div class=\"shortcut-icon-wrapper\">\n      <i class=\"fas fa-coins\"></i>\n    </div>\n    <div class=\"shortcut-label\">";
            out += &(te("rebate"));
            out += "</div>\n  </a>\n</div>\n";
            }
            out += "\n\n<div class=\"home-top\">\n    <!-- (২) গেম সার্চ -->\n    <form class=\"cs-search\" method=\"get\" action=\"/\" role=\"search\" aria-label=\"";
            out += &(te("hc_search_label"));
            out += "\">\n      ";
            if truthy(get(filter, "tab")) {
            out += "<input type=\"hidden\" name=\"tab\" value=\"";
            out += &(esc(get(filter, "tab")));
            out += "\">";
            }
            out += "\n      ";
            if truthy(get(filter, "brand")) {
            out += "<input type=\"hidden\" name=\"brand\" value=\"";
            out += &(esc(get(filter, "brand")));
            out += "\">";
            }
            out += "\n      ";
            if truthy(get(filter, "category")) {
            out += "<input type=\"hidden\" name=\"category\" value=\"";
            out += &(esc(get(filter, "category")));
            out += "\">";
            }
            out += "\n      ";
            if truthy(get(filter, "provider")) {
            out += "<input type=\"hidden\" name=\"provider\" value=\"";
            out += &(esc(get(filter, "provider")));
            out += "\">";
            }
            out += "\n      ";
            if truthy(get(filter, "letter")) {
            out += "<input type=\"hidden\" name=\"letter\" value=\"";
            out += &(esc(get(filter, "letter")));
            out += "\">";
            }
            out += "\n      <input type=\"search\" name=\"q\" value=\"";
            out += &(esc(get(filter, "q")));
            out += "\" maxlength=\"60\" placeholder=\"";
            out += &(te("hc_search_ph"));
            out += "\" aria-label=\"";
            out += &(te("hc_search_label"));
            out += "\">\n      <button type=\"submit\" class=\"cs-btn\">";
            out += &(te("hc_search_btn"));
            out += "</button>\n    </form>\n</div>\n\n";
            out += "\n<div class=\"main-cat-wrap\">\n<nav class=\"main-cat-nav\" id=\"mainCatNav\" aria-label=\"";
            out += &(te("main_categories"));
            out += "\">\n  ";
            for k in &tabs { let k = text(k); let active = get(filter, "tab").as_str() == Some(k.as_str()) || (k == "hot" && !filtered);
            out += "\n  <a href=\"";
            out += &(esc(&json!(format!("/?tab={k}#allGames"))));
            out += "\" class=\"main-cat-item";
            out += &(if active { " is-primary".to_string() } else { String::new() });
            out += "\"";
            out += &(if active { " aria-current=\"true\"".to_string() } else { String::new() });
            out += ">";
            if nb_tab_img(&k) {
            out += "<img class=\"main-cat-img\" src=\"";
            out += &(esc(&json!(format!("/images/tabs/{k}.png"))));
            out += "\" alt=\"\" aria-hidden=\"true\" width=\"42\" height=\"42\" loading=\"lazy\" decoding=\"async\">";
            } else {
            out += "<i class=\"fas ";
            out += &(esc(&json!(nb_tab_icon(&k))));
            out += "\"></i>";
            }
            out += "<span>";
            out += &(esc(&json!(nb_tab_label(&k, &t))));
            out += "</span></a>\n  ";
            }
            out += "\n</nav>\n<button type=\"button\" class=\"main-cat-next\" id=\"mainCatNext\" aria-label=\"";
            out += &(te("hc_more_categories"));
            out += "\" hidden><i class=\"fas fa-chevron-right\" aria-hidden=\"true\"></i></button>\n</div>\n<script nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\" src=\"/js/views/home-tabs.js?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\" defer></script>\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* ===== ক্যাসিনো-প্রথম লেআউট: মোবাইল = এক কলাম, ডেস্কটপ = বাম ক্যাটাগরি | মূল | ডান ম্যাচ ===== */\n  .cs-layout { display: grid; gap: 12px; padding: 0 12px 16px; grid-template-columns: minmax(0, 1fr);\n    grid-template-areas: \"top\" \"all\"; }\n  @media (min-width: 1024px) {\n    .cs-layout { grid-template-columns: minmax(0, 1fr); align-items: start;\n      grid-template-areas: \"top\" \"all\"; max-width: 1480px; margin: 0 auto; }\n  }\n  .cs-cats { grid-area: cats; }\n  .cs-top { grid-area: top; min-width: 0; }\n  .cs-matches { grid-area: matches; min-width: 0; }\n  .cs-all { grid-area: all; min-width: 0; }\n  .cs-matches .home-hub { margin: 0; }\n  @media (min-width: 1024px) { .cs-matches { position: sticky; top: 8px; } }\n\n  /* ক্যাটাগরি: মোবাইলে অনুভূমিক চিপ, ডেস্কটপে উল্লম্ব তালিকা */\n  .cs-cat-list { display: flex; gap: 8px; overflow-x: auto; scrollbar-width: none; -webkit-overflow-scrolling: touch; margin: 0; padding: 0; list-style: none; }\n  .cs-cat-list::-webkit-scrollbar { display: none; }\n  @media (min-width: 1024px) {\n    .cs-cats { background: var(--bg-surface); border: 1px solid var(--border-glass); border-radius: 14px; padding: 8px; position: sticky; top: 8px; }\n    .cs-cat-list { flex-direction: column; overflow: visible; gap: 4px; }\n  }\n  .cs-chip { display: inline-flex; align-items: center; justify-content: space-between; gap: 8px; flex: 0 0 auto; box-sizing: border-box;\n    min-height: 36px; padding: 7px 14px; border-radius: 20px; text-decoration: none; font-size: 12.5px; font-weight: 700;\n    color: var(--text-muted); background: rgba(255,255,255,.04); border: 1px solid rgba(255,255,255,.08); white-space: nowrap; }\n  .cs-chip small { opacity: .7; font-weight: 600; }\n  .cs-chip:hover { color: var(--text-main); }\n  .cs-chip:focus-visible, .cs-card:focus-visible, .cs-az a:focus-visible, .cs-btn:focus-visible, .cs-search input:focus-visible { outline: 2px solid var(--gold); outline-offset: 2px; }\n  .cs-chip.active { background: var(--grad-gold); color: #000; border-color: transparent; }\n  @media (min-width: 1024px) { .cs-cats .cs-chip { border-radius: 10px; width: 100%; } }\n\n  /* ব্যানার স্লাইডার (শুধু CSS scroll-snap, কোনো JS লাইব্রেরি নয়) */\n  .cs-banners { display: flex; gap: 10px; overflow-x: auto; scroll-snap-type: x mandatory; scrollbar-width: none; -webkit-overflow-scrolling: touch; border-radius: 14px; }\n  .cs-banners::-webkit-scrollbar { display: none; }\n  .cs-banner { flex: 0 0 100%; scroll-snap-align: start; display: block; border-radius: 14px; overflow: hidden; background: var(--bg-surface); }\n  .cs-banner img { display: block; width: 100%; height: auto; aspect-ratio: 16 / 6; object-fit: cover; }\n\n  .cs-search { display: flex; gap: 8px; margin: 12px 0; }\n  .cs-search input { flex: 1; min-width: 0; padding: 11px 14px; border-radius: 12px; border: 1px solid var(--border-glass); background: var(--bg-surface); color: var(--text-main); font-size: 14px; }\n  .cs-btn { padding: 10px 16px; border-radius: 12px; border: none; cursor: pointer; font-weight: 800; font-size: 13px; text-decoration: none; display: inline-flex; align-items: center;\n    background: var(--grad-gold) !important; color: #000 !important; }\n  .cs-btn.ghost { background: rgba(255,255,255,.06) !important; color: var(--text-main) !important; border: 1px solid var(--border-glass); }\n  .cs-sec-title { display: flex; justify-content: space-between; align-items: center; margin: 14px 0 8px; font-size: 15px; font-weight: 800; }\n  .cs-sec-title a { font-size: 12px; color: var(--gold); text-decoration: none; font-weight: 700; }\n  .cs-h-scroll { display: flex; gap: 10px; overflow-x: auto; scrollbar-width: none; -webkit-overflow-scrolling: touch; padding-bottom: 4px; }\n  .cs-h-scroll::-webkit-scrollbar { display: none; }\n  .cs-h-scroll .cs-card { flex: 0 0 132px; }\n  .cs-az { display: flex; flex-wrap: nowrap; gap: 6px; overflow-x: auto; scrollbar-width: none; margin: 0; padding: 0; list-style: none; }\n  .cs-az::-webkit-scrollbar { display: none; }\n  @media (min-width: 768px) { .cs-az { flex-wrap: wrap; overflow-x: visible; } }\n  .cs-az a { display: inline-flex; align-items: center; justify-content: center; min-width: 32px; height: 32px; border-radius: 8px; text-decoration: none; font-size: 12px; font-weight: 800;\n    color: var(--text-muted); background: rgba(255,255,255,.04); border: 1px solid rgba(255,255,255,.08); }\n  .cs-az a.active { background: var(--grad-gold); color: #000; border-color: transparent; }\n  .cs-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 8px; }\n  @media (min-width: 768px) { .cs-grid { grid-template-columns: repeat(auto-fill, minmax(130px, 1fr)); } }\n  .cs-grid .cs-meta { text-align: center; }\n  .cs-card { display: block; text-decoration: none; color: var(--text-main); background: var(--bg-card, var(--bg-surface)); border: 1px solid var(--border-glass); border-radius: 12px; overflow: hidden; }\n  .cs-card img, .cs-thumb-fallback { width: 100%; aspect-ratio: 1 / 1; object-fit: cover; display: flex; align-items: center; justify-content: center; font-size: 28px; background: rgba(255,255,255,.04); }\n  /* ফলব্যাক আর্টের ওপর গেমের নাম */\n  .art-box { position: relative; }\n  .art-name { display: none; position: absolute; left: 0; right: 0; top: 0; padding: 6px; text-align: center; font-size: 11px; font-weight: 800; line-height: 1.25; color: #fff; text-shadow: 0 1px 3px #000; overflow: hidden; max-height: 2.5em; }\n  .art-box.noimg .art-name { display: block; }\n  .cs-meta { padding: 7px 9px 9px; }\n  .cs-name { font-size: 12px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .cs-prov { font-size: 10.5px; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .cs-suspended { opacity: .55; cursor: not-allowed; filter: grayscale(.7); }\n  .cs-empty { grid-column: 1 / -1; text-align: center; padding: 24px; color: var(--text-muted); font-size: 13px; }\n  .cs-pager { display: flex; justify-content: center; gap: 10px; margin-top: 14px; }\n  .cs-block { margin-top: 12px; }\n  /* ট্যাবের প্রোভাইডার-লোগো সারি (সব, JILI, PG …) */\n  .cs-brands { display: flex; gap: 8px; overflow-x: auto; scrollbar-width: none; -webkit-overflow-scrolling: touch; margin: 0 0 12px; padding: 2px 0 4px; }\n  .cs-brands::-webkit-scrollbar { display: none; }\n  .cs-brand { flex: 0 0 auto; display: inline-flex; align-items: center; justify-content: center; min-width: 84px; height: 44px; padding: 4px 10px; box-sizing: border-box;\n    border-radius: 12px; text-decoration: none; background: rgba(255,255,255,.04); border: 1px solid rgba(255,255,255,.08);\n    color: var(--text-muted); font-size: 12px; font-weight: 800; white-space: nowrap; }\n  .cs-brand img { display: block; max-width: 96px; max-height: 32px; width: auto; height: auto; object-fit: contain; border-radius: 6px; }\n  .cs-brand.active { border-color: var(--gold); color: var(--text-main); background: var(--gold-soft, rgba(255,255,255,.08)); }\n  .cs-brand-all.active { background: var(--grad-gold); color: #000; border-color: transparent; }\n  .cs-brand:focus-visible { outline: 2px solid var(--gold); outline-offset: 2px; }\n</style>\n\n<div class=\"cs-layout\" id=\"casinoHome\">\n  <div class=\"cs-top\">\n\n\n    <!-- (৫) জনপ্রিয়, নতুন, প্রতি ক্যাটাগরির সারি (ফিল্টার সক্রিয় থাকলে লুকানো — নিচের গ্রিডে ফল) -->\n    ";
            if !filtered {
            out += "\n      ";
            for row in get(casino, "providerRows").as_array().cloned().unwrap_or_default() { let row = &row;
            out += "\n      <div class=\"cs-sec-title\"><span>";
            out += &(esc(get(row, "label")));
            out += "</span><a href=\"/?provider=";
            out += &(esc(&json!(encode_uri(&string_of(row.get("provider"))))));
            out += "#allGames\" aria-label=\"";
            out += &(esc(get(row, "label")));
            out += ": ";
            out += &(te("hc_see_all"));
            out += "\">";
            out += &(te("hc_see_all"));
            out += "</a></div>\n      <div class=\"cs-h-scroll\">";
            for g in get(row, "games").as_array().cloned().unwrap_or_default() {
            out += &inc(root, &l, lang, stamp, "home-game-card", json!({"g": g}));
            }
            out += "</div>\n      ";
            }
            out += "\n    ";
            }
            out += "\n  </div>\n\n\n  <!-- (৬) সব গেম — A-Z ক্রম, আইডেম্পোটেন্ট পেজিনেশন (একই URL = একই ফল) -->\n  <section class=\"cs-all\" id=\"allGames\" aria-label=\"";
            out += &(te("hc_all_games"));
            out += "\">\n    <div class=\"cs-sec-title\">\n      <span>";
            out += &(esc(&json!(if !filtered { t("cat_hot") } else if truthy(get(filter, "tab")) && !truthy(get(filter, "q")) { nb_tab_label(&text(get(filter, "tab")), &t) } else { t("hc_results") })));
            out += "</span>\n      ";
            if filtered {
            out += "<a href=\"/#allGames\">";
            out += &(te("hc_clear"));
            out += "</a>";
            } else {
            out += "<a href=\"";
            out += &(esc(&json!("/?tab=hot#allGames")));
            out += "\">";
            out += &(te("hc_see_all"));
            out += "</a>";
            }
            out += "\n    </div>\n    ";
            if !brands.is_empty() {
            out += "\n    <nav class=\"cs-brands\" aria-label=\"";
            out += &(te("hc_providers"));
            out += "\">\n      <a href=\"";
            out += &(esc(&json!(nb_home_url(filter, &json!({"brand": "", "page": "", "letter": ""})))));
            out += "#allGames\" class=\"cs-brand cs-brand-all";
            out += &(if !truthy(get(filter, "brand")) { " active".to_string() } else { String::new() });
            out += "\"";
            out += &(if !truthy(get(filter, "brand")) { " aria-current=\"true\"".to_string() } else { String::new() });
            out += ">";
            out += &(te("all"));
            out += "</a>\n      ";
            for b in &brands {
            out += "\n      <a href=\"";
            out += &(esc(&json!(nb_home_url(filter, &json!({"brand": get(b, "name"), "page": "", "letter": ""})))));
            out += "#allGames\" class=\"cs-brand";
            out += &(if strict_eq(filter.get("brand"), b.get("name")) { " active".to_string() } else { String::new() });
            out += "\"";
            out += &(if strict_eq(filter.get("brand"), b.get("name")) { " aria-current=\"true\"".to_string() } else { String::new() });
            out += " aria-label=\"";
            out += &(esc(get(b, "label")));
            out += "\">\n        ";
            if truthy(get(b, "logo")) {
            out += "<img src=\"";
            out += &(esc(get(b, "logo")));
            out += "\" alt=\"";
            out += &(esc(get(b, "label")));
            out += "\" loading=\"lazy\" decoding=\"async\" width=\"90\" height=\"34\">";
            } else {
            out += "<span>";
            out += &(esc(get(b, "label")));
            out += "</span>";
            }
            out += "\n      </a>\n      ";
            }
            out += "\n    </nav>\n    ";
            }
            out += "\n    ";
            if lobby_only {
            out += "\n    ";
            out += &inc(root, &l, lang, stamp, "lobby-banner", json!({"g": grid_games.first().cloned().unwrap_or(Value::Null), "kind": get(filter, "tab")}));
            out += "\n    ";
            } else {
            out += "\n    <div class=\"cs-grid\">\n      ";
            if grid_games.is_empty() {
            out += "<div class=\"cs-empty\">";
            out += &(te("no_games_found"));
            out += "</div>";
            }
            out += "\n      ";
            for g in &grid_games {
            out += &inc(root, &l, lang, stamp, "home-game-card", json!({"g": g.clone()}));
            }
            out += "\n    </div>\n    ";
            }
            out += "\n    ";
            if grid_page > 1.0 || truthy(get(grid, "hasMore")) {
            out += "\n    <div class=\"cs-pager\">\n      ";
            if grid_page > 1.0 {
            out += "<a class=\"cs-btn ghost\" rel=\"prev\" href=\"";
            out += &(esc(&json!(nb_home_url(filter, &json!({"page": if grid_page > 2.0 { json!(num_str(grid_page - 1.0)) } else { json!("") }})))));
            out += "#allGames\">";
            out += &(te("hc_prev"));
            out += "</a>";
            }
            out += "\n      ";
            if truthy(get(grid, "hasMore")) {
            out += "<a class=\"cs-btn\" rel=\"next\" href=\"";
            out += &(esc(&json!(nb_home_url(filter, &json!({"page": num_str(grid_page + 1.0)})))));
            out += "#allGames\">";
            out += &(te("hc_more"));
            out += "</a>";
            }
            out += "\n    </div>\n    ";
            }
            out += "\n  </section>\n</div>\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .home-hub { margin: 4px 12px 14px; padding: 12px; border-radius: 14px; background: var(--bg-surface); border: 1px solid var(--border-glass); }\n  .hh-head { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 6px 12px; margin-bottom: 8px; }\n  .hh-head h3 { margin: 0; font-size: 15px; line-height: 1.3; min-width: 0; overflow-wrap: anywhere; }\n  .hh-head a { font-size: 12px; color: var(--gold); text-decoration: none; font-weight: 700; white-space: nowrap; }\n  .hh-tabs { display: flex; flex-wrap: nowrap; align-items: center; gap: 8px; overflow-x: auto; -webkit-overflow-scrolling: touch; scrollbar-width: none; margin-bottom: 10px; padding-bottom: 2px; }\n  .hh-tabs::-webkit-scrollbar { display: none; }\n  /* style.css-এর গ্লোবাল `button { background:#f42a41 !important; color:#fff !important }` এই ট্যাবগুলোকে\n     লাল করে active অবস্থা মুছে দিত; তাই বেশি specificity + !important দিয়ে হাবের নিজস্ব রং ফেরানো হলো। */\n  .home-hub .hh-tab, .home-hub .hh-select { flex: 0 0 auto; box-sizing: border-box; min-height: 34px; padding: 7px 16px; border-radius: 20px; font-family: inherit; font-weight: 700; font-size: 12px; line-height: 1.2; white-space: nowrap; cursor: pointer; background: rgba(255,255,255,.04) !important; border: 1px solid rgba(255,255,255,.08) !important; color: var(--text-muted) !important; }\n  .home-hub .hh-tab:hover { background: rgba(255,255,255,.09) !important; color: var(--text-main, #fff) !important; }\n  .home-hub .hh-tab.active, .home-hub .hh-tab.active:hover { background: var(--grad-gold) !important; color: #000 !important; border-color: transparent !important; }\n  .home-hub .hh-select { max-width: 200px; text-overflow: ellipsis; }\n  @media (max-width: 480px) {\n    .home-hub { margin: 4px 8px 12px; padding: 10px; }\n    .home-hub .hh-tab, .home-hub .hh-select { padding: 7px 12px; }\n    .home-hub .hh-select { max-width: 150px; }\n  }\n  .hh-list { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 8px; }\n  .hh-row { display: block; padding: 10px; border-radius: 10px; background: rgba(255,255,255,.03); border: 1px solid rgba(255,255,255,.06); text-decoration: none; color: inherit; }\n  .hh-top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; font-size: 10px; color: var(--text-muted); }\n  .hh-league { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-transform: uppercase; letter-spacing: .4px; font-weight: 700; }\n  .hh-live { background: #dc2626; color: #fff; font-weight: 800; padding: 1px 8px; border-radius: 8px; animation: livedot 1.4s infinite; }\n  .hh-team { display: flex; align-items: center; gap: 8px; padding: 2px 0; font-size: 13px; font-weight: 700; }\n  .hh-name { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .hh-score { color: var(--gold); }\n  .hh-logo { width: 22px; height: 22px; border-radius: 50%; object-fit: contain; flex-shrink: 0; }\n  .hh-logo-ph { display: inline-flex; align-items: center; justify-content: center; font-size: 13px; }\n  .hh-empty, .hh-more { grid-column: 1 / -1; text-align: center; padding: 14px; font-size: 12px; color: var(--text-muted); text-decoration: none; }\n</style>\n<!-- ===== পেছনের 3D (চিপ, ছক্কা, তাস, ক্রিকেট বল, ফুটবল): সব কার্ডের পেছনে, ক্লিক আটকায় না ===== -->\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .hero-3d { position: fixed; top: 0; left: 0; width: 100%; height: 100vh; height: 100lvh; z-index: -1; overflow: hidden; pointer-events: none; opacity: 0; transition: opacity 1s ease; }\n  .hero-3d.is-on { opacity: .9; }\n  body.light-mode .hero-3d.is-on { opacity: .75; }\n  /* স্বচ্ছ বাক্সগুলো এই পেজে ঘন রঙের, যাতে 3D লেখার ওপর না আসে */\n  body:not(.light-mode) { --dm-glass: #101415; --dm-panel: #0A1110; --bg-card: #0E1413; }\n  body.light-mode { --bg-card: #FFFFFF; }\n  .hero-3d canvas { display: block; width: 100%; height: 100%; }\n</style>\n<div id=\"hero-3d\" class=\"hero-3d\" aria-hidden=\"true\" data-three=\"/js/vendor/three.module.js?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\"></div>\n<script src=\"/js/views/index-hero3d.js\"></script>\n\n\n<!-- ===== Mega Jackpot + Recent Big Wins ===== -->\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n/* Mega Jackpot */\n.mega-jackpot {\n  margin: 20px 0 15px;\n}\n.jackpot-container {\n  background: linear-gradient(90deg, #c8102e, #f5c400, #c8102e);\n  border-radius: 0;\n  padding: 18px 20px;\n  display: flex;\n  align-items: center;\n  position: relative;\n  overflow: hidden;\n  border-top: 4px solid #ffd700;\n  border-bottom: 4px solid #ffd700;\n  box-shadow: 0 0 25px rgba(255, 215, 0, 0.8);\n  min-height: 145px;\n}\n.jackpot-container::before {\n  content: '';\n  position: absolute;\n  top: -50%;\n  left: -50%;\n  width: 60%;\n  height: 200%;\n  background: linear-gradient(transparent, rgba(255,255,255,0.5), transparent);\n  transform: rotate(25deg);\n  animation: shine 4s linear infinite;\n}\n@keyframes shine {\n  0% { transform: translateX(-100%) rotate(25deg); }\n  100% { transform: translateX(300%) rotate(25deg); }\n}\n.jackpot-text h2 {\n  color: white;\n  font-size: 27px;\n  font-weight: 900;\n  margin: 0 0 8px 0;\n  text-shadow: 0 0 12px gold;\n}\n.jackpot-amount {\n  color: white;\n  font-size: 31px;\n  font-weight: bold;\n  text-shadow: 2px 2px 8px rgba(0,0,0,0.6);\n}\n/* Recent Big Wins */\n.recent-wins {\n  margin: 0 0 20px;\n  background: var(--bg-card);\n  border-radius: 0;\n  padding: 12px;\n  border-top: 2px solid var(--gold);\n  border-bottom: 2px solid var(--gold);\n}\n.recent-wins h3 {\n  color: var(--text-accent);\n  margin: 0 0 12px 0;\n  font-size: 18px;\n  text-align: center;\n}\n.wins-container {\n  height: 220px;\n  overflow: hidden;\n  position: relative;\n}\n.win-item {\n  display: flex;\n  justify-content: space-between;\n  align-items: center;\n  color: var(--text-main);\n  padding: 9px 8px;\n  border-bottom: 1px solid var(--border-glass);\n  font-size: 14px;\n}\n.win-item:last-child { border-bottom: none; }\n.game-name { color: var(--gold-hover); font-weight: 500; }\n.win-amount { color: var(--green); font-weight: bold; }\n.win-empty { padding: 14px 4px; text-align: center; color: var(--text-muted); font-size: 12.5px; }\n.jackpot-tagline { color: #fff; font-size: 13px; font-weight: 700; margin-top: 6px; text-shadow: 0 2px 6px rgba(0,0,0,.5); }\n</style>\n<!-- Mega Jackpot -->\n<!-- Recent Big Wins — আসল ডেটা /games/api/recent-wins থেকে (শুধু আসল হোম) -->\n";
            if !filtered {
            out += "\n<div class=\"recent-wins\">\n  <h3>";
            out += &(te("ui_recent_big_wins"));
            out += "</h3>\n  <div class=\"wins-container\" id=\"winsContainer\">\n    <div class=\"win-empty\" id=\"winsState\">";
            out += &(te("loading"));
            out += "</div>\n  </div>\n</div>\n<!--\n  আগে এখানে একটা স্থির, বানানো আট-অঙ্কের টাকার অঙ্ক লেখা ছিল যা কোনো ব্যাকএন্ড\n  ডেটার সাথে যুক্ত ছিল না। ব্যাকএন্ডে কোনো জ্যাকপট পুল টেবিল নেই, তাই বানানো\n  সংখ্যার বদলে ব্র্যান্ডিং ব্যানার হিসেবে রাখা হলো — কোনো আর্থিক দাবি ছাড়া।\n-->\n<div class=\"mega-jackpot\">\n  <div class=\"jackpot-container\">\n    <div class=\"jackpot-text\">\n      <h2>";
            out += &(te("ui_mega_jackpot"));
            out += "</h2>\n      <div class=\"jackpot-tagline\">";
            out += &(te("jackpot_tagline"));
            out += "</div>\n    </div>\n    <div class=\"jackpot-girl\">\n      <video class=\"dz48-13\" src=\"/videos/jackpot-girl.mp4\" poster=\"/images/hero/mega-jackpot.svg\" autoplay loop muted playsinline></video>\n    </div>\n  </div>\n</div>\n";
            }
            out += "\n<script src=\"/js/game-img-fallback.js\"></script>\n<script src=\"/js/views/index.js\"></script>\n\n<!-- ===== Footer: শুধু মূল হোমে; ক্যাটাগরি/সার্চের ভেতরে শুধু গেম ===== -->\n";
            if !filtered {
            out += &inc(root, &l, lang, stamp, "partials-footer", json!({"showHomeFeatures": true}));
            }
            out += "\n\n";
            out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
            out += "\n";
            out += &inc(root, &l, lang, stamp, "reward-modal-assets", json!({}));
            out += "\n";
            if !filtered {
            out += &inc(root, &l, lang, stamp, "partials-floating-promo", json!({}));
            out += &inc(root, &l, lang, stamp, "home-popups", json!({}));
            }
            out += "\n\n</body></html>\n";
            out
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use std::path::Path;
    fn r(name: &str, locals: Value) -> String { crate::partials::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }
    #[test]
    fn parity_night2() {
        // coins (footer/floating-promo অন্য ব্যাচের — এখানে খালি)
        let out = r("coins", json!({"lang":"bn","cspNonce":"n1","coins":500,
            "transactions":[{"created_at":"2026-01-02T00:00:00.000Z","type":"bonus","description":"<d>","amount":50},
                            {"created_at":"2026-01-03T00:00:00.000Z","type":"bet","description":"x","amount":-20}]}));
        assert!(out.contains("tx-positive") && out.contains("+50 🪙") && out.contains("&lt;d&gt;")
            && out.contains("tx-negative") && out.contains(">500</div>"), "{out}");
        // extra/invitation
        let out = r("extra-invitation", json!({"lang":"en","referralCode":"<CODE>","referralLink":"https://x/?a=1","referralCount":3,"bonusEarned":12345}));
        assert!(out.contains("&lt;CODE&gt;") && out.contains("12,345") && out.contains("\"referralCode\":\"\\u003cCODE\\u003e\""), "{out}");
        // registration
        let out = r("registration", json!({"siteName":"Bet420","formRenderedAt":123,"ref":"<REF>","captcha":{"question":"2+2?"}}));
        assert!(out.contains("value=\"&lt;REF&gt;\"") && out.contains("2+2?") && out.contains("/auth/google"), "{out}");
        let out = r("registration", json!({"siteName":"Bet420","inApp":true}));
        assert!(!out.contains("/auth/google"), "{out}");
        // profile (footer অন্য ব্যাচের — এখানে খালি)
        let out = r("profile", json!({"cspNonce":"n","siteName":"Bet420",
            "profileUser":{"username":"<mahmud>","email":"m@x","coins":750,"referral_code":"REF1"}}));
        assert!(out.contains("&lt;mahmud&gt;") && out.contains("৳ 750") && out.contains("REF1")
            && out.contains("\"referralCode\":\"REF1\""), "{out}");
        // profile/history
        let out = r("profile-history", json!({"lang":"en","cspNonce":"n",
            "h":{"filter":{"tab":"all","status":"","quick":"today","from":"","to":""},
                "tabs":["all","casino"],"byTab":{"all":{"n":2,"stake":1000,"valid":900,"win":1200,"pnl":200},
                    "casino":{"n":2,"stake":1000,"valid":900,"win":1200,"pnl":200}},
                "items":[{"title":"<Game>","status":"won","tab":"casino","detail":"d1","at":"2026-01-02T03:04:05.000Z","stake":500,"win":800}],
                "summary":{"stake":1000,"valid":900,"win":1200,"pnl":200}}}));
        assert!(out.contains("&lt;Game&gt;") && out.contains("bh-st won") && out.contains("500.00")
            && out.contains("+300.00") && out.contains("/profile/stats?"), "{out}");
        let out = r("profile-history", json!({"lang":"en","page":"stats","cspNonce":"n",
            "h":{"filter":{"tab":"all","status":"","quick":"all","from":"","to":""},
                "tabs":["all","casino"],"byTab":{"all":{"n":2,"stake":1000,"valid":900,"win":1200,"pnl":200},
                    "casino":{"n":2,"stake":1000,"valid":900,"win":1200,"pnl":200}},
                "items":[],"summary":{"stake":1000,"valid":900,"win":1200,"pnl":200}}}));
        assert!(out.contains("bh-table") && out.contains("data-count=\"2\"") && out.contains("+200.00"), "{out}");
        // index (announcements/footer/floating-promo অন্য ব্যাচের — এখানে খালি)
        let out = r("index", json!({"lang":"en","cspNonce":"n","assetVersion":"v1","user":{"id":1},
            "casino":{"filtered":false,"filters":{"tab":"","brand":"","q":"","category":"","provider":"","letter":""},
                "tabs":["hot","slots"],"brands":[{"name":"Jili","label":"<Jili>","logo":""}],
                "providerRows":[{"label":"Row1","provider":"a b","games":[{"name":"<G1>","provider":"p","provider_game_id":"1","fallback_art":"/f.png"}]}],
                "grid":{"games":[{"name":"G2","provider":"p","provider_game_id":"2","fallback_art":"/f.png"}],"page":2,"hasMore":true}}}));
        assert!(out.contains("banner-1-en.webp") && out.contains("banner-10-en.webp") && out.contains("ps-dot active"), "{out}");
        assert!(out.contains("/?tab=hot#allGames") && out.contains("&lt;Jili&gt;") && out.contains("provider=a%20b#allGames"), "{out}");
        assert!(out.contains("page=3#allGames") && out.contains("recent-wins"), "{out}");
        assert_eq!(crate::partials::name_for_path("/app/views/coins.ejs"), Some("coins"));
        assert_eq!(crate::partials::name_for_path("/app/views/extra/invitation.ejs"), Some("extra-invitation"));
        assert_eq!(crate::partials::name_for_path("/app/views/registration.ejs"), Some("registration"));
        assert_eq!(crate::partials::name_for_path("/app/views/profile.ejs"), Some("profile"));
        assert_eq!(crate::partials::name_for_path("/app/views/profile/history.ejs"), Some("profile-history"));
        assert_eq!(crate::partials::name_for_path("/app/views/index.ejs"), Some("index"));
    }
}

}
