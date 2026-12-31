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
