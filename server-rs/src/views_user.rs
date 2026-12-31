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

pub(crate) mod night3 {
//! night-batch-3 views_user পেজ — native Rust rendering (partials.rs থেকে সরানো; helper duplicate, existing function অপরিবর্তিত)।
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "extra-promotion" => {
let mut out = String::new();
out += &inc(root, &l, lang, stamp, "head", json!({}));
out += "\n";
out += &inc(root, &l, lang, stamp, "navbar", json!({}));
out += "\n\n<div class=\"container ix53-1\">\n    <!-- Promotion Header -->\n    <div class=\"ix53-2\">\n        <div class=\"im53-1\">🎁</div>\n        <h1 class=\"ix53-3\">";
out += &(te("promotion_center"));
out += "</h1>\n        <p class=\"dz53-1\">";
out += &(te("best_offers_msg"));
out += "</p>\n    </div>\n\n    <!-- Category Filter -->\n    <div class=\"ix53-4\">\n        <style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .sp27-1.sp27-1 { display: grid; gap: 20px; }\n  .sp27-2.sp27-2 { height: 140px; background: linear-gradient(135deg, #f59e0b, #ef4444); display: flex; align-items: center; justify-content: center; position: relative; }\n  .sp27-3.sp27-3 { display: flex; justify-content: space-between; align-items: center; }\n  .sp27-4.sp27-4 { display: flex; align-items: center; gap: 5px; }\n  .sp27-5.sp27-5 { height: 140px; background: linear-gradient(135deg, #8b5cf6, #3b82f6); display: flex; align-items: center; justify-content: center; position: relative; }\n  .sp27-6.sp27-6 { height: 140px; background: linear-gradient(135deg, #10b981, #06b6d4); display: flex; align-items: center; justify-content: center; position: relative; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz53-1 { color: rgba(255,255,255,0.8); font-size: 13px; }\n  .dz53-2 { flex: 0 0 auto; padding: 10px 20px; background: var(--grad-gold); color: #000; border-radius: 12px; font-size: 13px; font-weight: 700; cursor: pointer; }\n  .dz53-3 { flex: 0 0 auto; padding: 10px 20px; background: rgba(255,255,255,0.05); color: var(--text-main); border-radius: 12px; font-size: 13px; font-weight: 700; cursor: pointer; border: 1px solid var(--border-glass); }\n  .dz53-4 { background: var(--bg-card); border-radius: 20px; overflow: hidden; border: 1px solid var(--border-glass); box-shadow: 0 5px 20px rgba(0,0,0,0.2); }\n  .dz53-5 { text-align: center; color: var(--text-main); text-shadow: 0 2px 10px rgba(0,0,0,0.3); }\n  .dz53-6 { font-size: 40px; font-weight: 900; line-height: 1; }\n  .dz53-7 { font-size: 14px; font-weight: 700; margin-top: 5px; text-transform: uppercase; letter-spacing: 1px; }\n  .dz53-8 { position: absolute; top: 15px; left: 15px; background: rgba(0,0,0,0.4); padding: 4px 10px; border-radius: 6px; font-size: 10px; font-weight: 700; color: #fff; }\n  .dz53-9 { padding: 20px; }\n  .dz53-10 { color: var(--text-main); font-size: 16px; font-weight: 700; margin-bottom: 8px; }\n  .dz53-11 { color: var(--text-muted); font-size: 12px; margin-bottom: 20px; line-height: 1.6; }\n  .dz53-12 { color: var(--text-accent); font-size: 11px; }\n  .dz53-13 { color: var(--text-muted); font-size: 11px; }\n  .dz53-14 { padding: 8px 20px; font-size: 12px; border-radius: 10px; background: var(--grad-gold); color: #000; }\n  .dz53-15 { padding: 8px 20px; font-size: 12px; border-radius: 10px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix53-1 { padding: 15px; padding-bottom: 100px; }\n  .ix53-2 { background: linear-gradient(135deg, #009625, #006519); border-radius: 24px; padding: 30px 20px; margin-bottom: 25px; text-align: center; border: 1px solid rgba(255,255,255,0.1); position: relative; overflow: hidden; box-shadow: 0 10px 30px rgba(0,0,0,0.3); }\n  .ix53-3 { color: var(--text-main); font-size: 24px; font-weight: 800; margin-bottom: 8px; }\n  .ix53-4 { display: flex; gap: 10px; margin-bottom: 25px; overflow-x: auto; padding-bottom: 5px; scrollbar-width: none; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im53-1 { position: absolute; right: -20px; bottom: -20px; font-size: 100px; opacity: 0.1; }div::-webkit-scrollbar { display: none; }</style>\n        <div class=\"promo-cat active dz53-2\">";
out += &(te("all"));
out += "</div>\n        <div class=\"promo-cat dz53-3\">";
out += &(te("deposit"));
out += "</div>\n        <div class=\"promo-cat dz53-3\">";
out += &(te("football"));
out += "</div>\n        <div class=\"promo-cat dz53-3\">";
out += &(te("menu_slots"));
out += "</div>\n    </div>\n\n    <!-- Promo Cards -->\n    <div class=\"sp27-1\">\n\n        <!-- Welcome Bonus -->\n        <div class=\"promo-card dz53-4\">\n            <div class=\"sp27-2\">\n                <div class=\"dz53-5\">\n                    <div class=\"dz53-6\">";
out += &(te("promo_stat_pct100"));
out += "</div>\n                    <div class=\"dz53-7\">";
out += &(te("promo_welcome_bonus"));
out += "</div>\n                </div>\n                <div class=\"dz53-8\">";
out += &(te("ui_new_user"));
out += "</div>\n            </div>\n            <div class=\"dz53-9\">\n                <h3 class=\"dz53-10\">";
out += &(te("promo_welcome_title"));
out += "</h3>\n                <p class=\"dz53-11\">";
out += &(te("promo_welcome_desc"));
out += "</p>\n                <div class=\"sp27-3\">\n                    <div class=\"sp27-4\">\n                        <i class=\"fas fa-clock dz53-12\"></i>\n                        <span class=\"dz53-13\">";
out += &(te("valid_until"));
out += ": ";
out += &(te("lifetime"));
out += "</span>\n                    </div>\n                    <a href=\"/payment/deposit\" class=\"btn btn-primary dz53-14\">";
out += &(te("get_now"));
out += "</a>\n                </div>\n            </div>\n        </div>\n\n        <!-- Referral Bonus -->\n        <div class=\"promo-card dz53-4\">\n            <div class=\"sp27-5\">\n                <div class=\"dz53-5\">\n                    <div class=\"dz53-6\">";
out += &(te("promo_stat_amt3000"));
out += "</div>\n                    <div class=\"dz53-7\">";
out += &(te("promo_referral_bonus"));
out += "</div>\n                </div>\n                <div class=\"dz53-8\">";
out += &(te("ui_hot"));
out += "</div>\n            </div>\n            <div class=\"dz53-9\">\n                <h3 class=\"dz53-10\">";
out += &(te("promo_referral_title"));
out += "</h3>\n                <p class=\"dz53-11\">";
out += &(te("promo_referral_desc"));
out += "</p>\n                <div class=\"sp27-3\">\n                    <div class=\"sp27-4\">\n                        <i class=\"fas fa-clock dz53-12\"></i>\n                        <span class=\"dz53-13\">";
out += &(te("valid_until"));
out += ": ";
out += &(te("lifetime"));
out += "</span>\n                    </div>\n                    <a href=\"/profile/referral\" class=\"btn btn-primary dz53-15\">";
out += &(te("invite_friends_title"));
out += "</a>\n                </div>\n            </div>\n        </div>\n\n        <!-- Cashback Bonus -->\n        <div class=\"promo-card dz53-4\">\n            <div class=\"sp27-6\">\n                <div class=\"dz53-5\">\n                    <div class=\"dz53-6\">";
out += &(te("promo_stat_pct10"));
out += "</div>\n                    <div class=\"dz53-7\">";
out += &(te("promo_daily_cashback"));
out += "</div>\n                </div>\n            </div>\n            <div class=\"dz53-9\">\n                <h3 class=\"dz53-10\">";
out += &(te("promo_cashback_title"));
out += "</h3>\n                <p class=\"dz53-11\">";
out += &(te("promo_cashback_desc"));
out += "</p>\n                <div class=\"sp27-3\">\n                    <div class=\"sp27-4\">\n                        <i class=\"fas fa-clock dz53-12\"></i>\n                        <span class=\"dz53-13\">";
out += &(te("valid_until"));
out += ": ";
out += &(te("daily"));
out += "</span>\n                    </div>\n                    <button class=\"btn btn-secondary dz53-15\">";
out += &(te("details"));
out += "</button>\n                </div>\n            </div>\n        </div>\n\n    </div>\n</div>\n\n";
out += &inc(root, &l, lang, stamp, "bottom-nav", json!({}));
out += "\n</body></html>\n";
out
        }
        "profile-modals-referral" => {

let en = get(&l, "lang").as_str() == Some("en");
let stats = get(&l, "stats");
let funnel = get(&l, "funnel");
let share = get(&l, "share");
let ns = get(stats, "nextStep");
let prog = get(stats, "program");
let ref_link = if truthy(share) { get(share, "link").clone() } else { Value::Null };
let fmt_n = |v: Option<&Value>| locale_num(Some(&json!(js_num(v))), en);
let mut out = String::new();
out += "\n<div class=\"pm-frag\" data-pm-title=\"👥 ";
out += &(te("invite_friends_title"));
out += "\">\n  <div class=\"pm-tabs\" role=\"tablist\">\n    <button type=\"button\" role=\"tab\" class=\"pm-on\" aria-selected=\"true\" data-pm-tab=\"overview\">";
out += &(te("pm_tab_overview"));
out += "</button>\n    <button type=\"button\" role=\"tab\" aria-selected=\"false\" data-pm-tab=\"goal\">";
out += &(te("pm_tab_bonus"));
out += "</button>\n    <button type=\"button\" role=\"tab\" aria-selected=\"false\" data-pm-tab=\"team\">";
out += &(te("pm_tab_team"));
out += "</button>\n    <button type=\"button\" role=\"tab\" aria-selected=\"false\" data-pm-tab=\"history\">";
out += &(te("pm_tab_history"));
out += "</button>\n  </div>\n\n  <div data-pm-panel=\"overview\">\n    <div class=\"pm-hero\">\n      <div class=\"pm-hero-ico\" aria-hidden=\"true\">🏆</div>\n      <div class=\"pm-hero-lbl\">";
out += &(te("eg_title"));
out += "</div>\n      <div class=\"pm-hero-num\">৳ ";
out += &(esc(&json!(fmt_n(stats.get("totalEarnings")))));
out += "</div>\n      <div class=\"pm-hero-sub\">";
out += &(te("ref_tagline"));
out += "</div>\n    </div>\n    <div class=\"pm-stats\">\n      <div><b>";
out += &(esc(&json!(fmt_n(funnel.get("clicks")))));
out += "</b><span>";
out += &(te("ref_funnel_clicks"));
out += "</span></div>\n      <div><b>";
out += &(esc(&json!(fmt_n(funnel.get("signups")))));
out += "</b><span>";
out += &(te("ref_funnel_signups"));
out += "</span></div>\n      <div><b>";
out += &(esc(&json!(fmt_n(funnel.get("deposits")))));
out += "</b><span>";
out += &(te("ref_funnel_deposits"));
out += "</span></div>\n      <div><b>";
out += &(esc(&json!(fmt_n(stats.get("totalReferrals")))));
out += "</b><span>";
out += &(te("total_referrals"));
out += "</span></div>\n      <div><b>";
out += &(esc(&json!(fmt_n(stats.get("successfulReferrals")))));
out += "</b><span>";
out += &(te("successful_referrals"));
out += "</span></div>\n      <div><b>";
out += &(esc(&json!(fmt_n(Some(&json!(if truthy(get(stats, "pendingReferrals")) { js_num(stats.get("pendingReferrals")) } else { 0.0 }))))));
out += "</b><span>";
out += &(te("ref_pending_label"));
out += "</span></div>\n    </div>\n    ";
if truthy(ns) {
out += "\n    <div class=\"pm-note-card\"><strong>";
out += &(te("ref_next_title"));
out += "</strong>\n      <div>\n      ";
if get(ns, "state").as_str() == Some("max") {
out += &(esc(&json!(js_replace(&t("ref_next_max"), "{bonus}", &fmt_n(ns.get("bonus"))))));
out += "\n      ";
} else if get(ns, "state").as_str() == Some("up") {
out += &(esc(&json!(js_replace(&js_replace(&t("ref_next_up"), "{need}", &fmt_n(ns.get("needDeposit"))), "{bonus}", &fmt_n(ns.get("bonus"))))));
out += "\n      ";
} else {
out += &(esc(&json!(js_replace(&js_replace(&t("ref_next_first"), "{need}", &fmt_n(ns.get("needDeposit"))), "{bonus}", &fmt_n(ns.get("bonus"))))));
}
out += "\n      </div>\n    </div>\n    ";
}
out += "\n    <h3 class=\"pm-h\">";
out += &(te("your_referral_link"));
out += "</h3>\n    <div class=\"pm-copy\">\n      <code class=\"pm-copy-txt\">";
out += &(esc(&json!(or(&ref_link, "N/A"))));
out += "</code>\n      ";
if truthy(&ref_link) {
out += "<button type=\"button\" class=\"pm-btn pm-btn-gold\" data-pm-copy=\"";
out += &(esc(&ref_link));
out += "\" data-pm-copied=\"";
out += &(te("ref_link_copied"));
out += "\">";
out += &(te("copy_short"));
out += "</button>";
}
out += "\n    </div>\n    ";
if truthy(share) {
out += "\n    <p class=\"pm-sub\">";
out += &(te("ref_share_via"));
out += "</p>\n    <div class=\"pm-share\">\n      <a class=\"pm-btn\" href=\"";
out += &(esc(get(share, "whatsapp")));
out += "\" target=\"_blank\" rel=\"noopener noreferrer\">WhatsApp</a>\n      <a class=\"pm-btn\" href=\"";
out += &(esc(get(share, "telegram")));
out += "\" target=\"_blank\" rel=\"noopener noreferrer\">Telegram</a>\n      <a class=\"pm-btn\" href=\"";
out += &(esc(get(share, "facebook")));
out += "\" target=\"_blank\" rel=\"noopener noreferrer\">Facebook</a>\n      <a class=\"pm-btn\" href=\"";
out += &(esc(get(share, "messenger")));
out += "\" rel=\"noopener noreferrer\">Messenger</a>\n    </div>\n    <button type=\"button\" class=\"pm-btn pm-btn-gold pm-wide\" data-pm-share=\"";
out += &(esc(&ref_link));
out += "\" data-pm-share-title=\"";
out += &(te("ref_share_title"));
out += "\" data-pm-share-text=\"";
out += &(te("ref_share_text"));
out += "\">";
out += &(te("share"));
out += "</button>\n    ";
}
out += "\n  </div>\n\n  <div data-pm-panel=\"goal\" hidden>\n    ";
if truthy(prog) && get(prog, "mode").as_str() == Some("slab") {
out += "\n    <h3 class=\"pm-h\">";
out += &(te("ref_slab_title"));
out += "</h3>\n    <ul class=\"pm-list\">\n      ";
for sl in get(prog, "slabs").as_array().cloned().unwrap_or_default() { let sl = &sl;
out += "\n      <li class=\"pm-item\"><span class=\"pm-item-main\">";
out += &(esc(&json!(if get(sl, "max").is_null() { js_replace(&t("ref_slab_plus"), "{from}", &fmt_n(sl.get("min"))) } else { js_replace(&js_replace(&t("ref_slab_range"), "{from}", &fmt_n(sl.get("min"))), "{to}", &fmt_n(sl.get("max"))) })));
out += "</span><span class=\"pm-chip pm-chip-gold\">";
out += &(esc(&json!(fmt_n(sl.get("amount")))));
out += " ";
out += &(te("ref_taka"));
out += "</span></li>\n      ";
}
out += "\n    </ul>\n    ";
} else {
out += "\n    <h3 class=\"pm-h\">";
out += &(te("next_referral_reward"));
out += "</h3>\n    <p class=\"pm-note-card\"><strong>";
out += &(esc(&json!(match stats.get("nextBonus") { None | Some(Value::Null) => String::new(), Some(v) => format!("{} {}", fmt_n(Some(v)), t("ref_taka")) })));
out += "</strong></p>\n    ";
}
out += "\n    ";
if truthy(prog) {
out += "\n    <p class=\"pm-foot\">";
out += &(esc(&json!(js_replace(&t("ref_condition_min"), "{min}", &fmt_n(prog.get("minDeposit"))))));
out += "<br>";
out += &(esc(&json!(js_replace(&js_replace(&t("ref_turnover_note"), "{s}", &fmt_n(get(prog, "turnover").get("sports"))), "{c}", &fmt_n(get(prog, "turnover").get("casino"))))));
out += "</p>\n    ";
}
out += "\n    <p class=\"pm-foot\">";
out += &(te("ref_first_deposit_info"));
out += "</p>\n  </div>\n\n  <div data-pm-panel=\"team\" hidden>\n    ";
if get(stats, "team").as_array().is_some_and(|a| !a.is_empty()) {
out += "\n    <ul class=\"pm-list\">\n      ";
for m in get(stats, "team").as_array().cloned().unwrap_or_default() { let m = &m;
out += "\n      <li class=\"pm-item\"><span class=\"pm-item-main\">";
out += &(esc(get(m, "username")));
out += "<small>";
out += &(esc(&json!(locale_day(m.get("created_at"), en))));
out += "</small></span>\n        ";
if truthy(get(m, "signup_bonus_paid")) && !truthy(get(m, "bonus_held")) {
out += "<span class=\"pm-chip pm-chip-green\">";
out += &(te("ref_status_bonus_received"));
out += "</span>";
} else {
out += "<span class=\"pm-chip\">";
out += &(te("ref_status_pending"));
out += "</span>";
}
out += "</li>\n      ";
}
out += "\n    </ul>\n    ";
} else {
out += "<p class=\"pm-empty\">";
out += &(te("no_referrals_yet"));
out += "</p>";
}
out += "\n  </div>\n\n  <div data-pm-panel=\"history\" hidden>\n    ";
if get(stats, "history").as_array().is_some_and(|a| !a.is_empty()) {
out += "\n    <ul class=\"pm-list\">\n      ";
for h in get(stats, "history").as_array().cloned().unwrap_or_default() { let h = &h;
out += "\n      <li class=\"pm-item\"><span class=\"pm-item-main\">";
out += &(esc(&json!(match get(h, "reason").as_str() {
        Some("signup" | "first_deposit") => format!("🎁 {}", t("ref_signup_bonus")),
        Some("loss_commission") => format!("💸 {}", t("ref_deposit_rate_commission")),
        _ => format!("💸 {}", js_replace(&t("ref_commission"), "{level}", &js_str(h, "level"))),
    })));
out += "\n        <small>";
out += &(esc(&json!(or(get(h, "from_username"), &t("ref_user")))));
out += " · ";
out += &(esc(&json!(locale_day(h.get("created_at"), en))));
out += "</small></span>\n        <span class=\"pm-chip pm-chip-green\">+";
out += &(esc(&json!(fmt_n(h.get("amount")))));
out += "</span></li>\n      ";
}
out += "\n    </ul>\n    ";
} else {
out += "<p class=\"pm-empty\">";
out += &(te("no_earnings_yet"));
out += "</p>";
}
out += "\n  </div>\n</div>\n";
out
        }
        "profile-security" => {

let en = get(&l, "lang").as_str() == Some("en");
let user = get(&l, "user");
let pin = get(&l, "pinStatus");
let pin_on = truthy(pin) && truthy(get(pin, "configured"));
let email_status = get(&l, "emailStatus");
let is_detail = truthy(get(&l, "isDetail"));
let active_tab = get(&l, "activeTab").as_str().unwrap_or("");
let sc_score = if get(&l, "safetyScore").is_number() { js_num(l.get("safetyScore")) } else { 0.0 };
let sc_level = or(get(&l, "safetyLevel"), "low");
let sc_level_label = match sc_level.as_str() {
    "high" => t("sec_safety_high"), "medium" => t("sec_safety_medium"), _ => t("sec_safety_low"),
};
let sc_bolts = (sc_score / 20.0).round() as i64;
let checklist: Vec<(&str, bool, String, String, &str, &str)> = vec![
    ("fa-user", truthy(get(&l, "personalInfoComplete")), t("sec_personal_info_title"),
     if truthy(get(&l, "personalInfoComplete")) { t("sec_personal_info_complete") } else { t("sec_personal_info_incomplete") },
     "tab", "personal"),
    ("fa-coins", truthy(get(&l, "hasCryptoWallet")), t("sec_add_crypto_wallet"),
     if truthy(get(&l, "hasCryptoWallet")) { t("sec_crypto_wallet_added") } else { t("sec_add_crypto_wallet_desc") },
     "link", "/profile/cards"),
    ("fa-wallet", truthy(get(&l, "hasEwallet")), t("sec_bind_ewallet"),
     if truthy(get(&l, "hasEwallet")) { t("sec_ewallet_added") } else { t("sec_bind_ewallet_desc") },
     "link", "/profile/cards"),
    ("fa-lock", truthy(get(&l, "passwordChangedAt")), t("sec_change_login_password"),
     t("sec_password_mix_hint"), "tab", "security"),
    ("fa-shield-halved", pin_on, t("sec_transaction_password"),
     if pin_on { t("sec_transaction_password_set") } else { t("sec_transaction_password_desc") },
     "tab", "security"),
];
let bank_cards = get(&l, "bankCards").as_array().cloned().unwrap_or_default();
let sessions = get(&l, "activeSessions").as_array().cloned().unwrap_or_default();
let recent_logins = get(&l, "recentLogins").as_array().cloned().unwrap_or_default();
let recent_activity = get(&l, "recentActivity").as_array().cloned().unwrap_or_default();
let short_dt = |v: Option<&Value>| -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (_, m, d, h, min, _) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    if get(&l, "lang").as_str() == Some("bn") {
        const MON: [&str; 12] = ["জানু", "ফেব", "মার্চ", "এপ্রি", "মে", "জুন", "জুল", "আগ", "সেপ", "অক্টো", "নভে", "ডিসে"];
        bangla_digits(&format!("{d} {}, {h12:02}:{min:02} {}", MON[(m - 1) as usize], if h < 12 { "AM" } else { "PM" }))
    } else {
        const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        format!("{} {d}, {h12:02}:{min:02} {}", MON[(m - 1) as usize], if h < 12 { "AM" } else { "PM" })
    }
};
let mut out = String::new();
out += &inc(root, &l, lang, stamp, "head", json!({}));
out += "\n<style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">\n  /* এই সাতটা ঘোষণা আগে ইনলাইন `style=\"...\"`-এ ছিল, কারণ প্রতিটাতে একটা\n     শর্তনির্ভর রঙ ছিল (it.ok, pinStatus.configured, d.is_current)। শর্তটা রঙের বদলে ক্লাসের নামে\n     সরিয়ে দিলে ঘোষণাগুলো স্থির হয়ে যায় এবং পুরোপুরি CSS-এ রাখা যায় —\n     style-src-attr ছাড়াই। */\n  .sc-card { cursor: pointer; background: rgba(255,255,255,0.03); border-radius: 14px; padding: 12px; border: 1px solid var(--border-glass); display: flex; gap: 10px; align-items: flex-start; }\n  .sc-card.is-ok { border-color: rgba(16,185,129,0.25); }\n  .sc-card.is-bad { border-color: rgba(239,68,68,0.3); }\n  .sc-card-icon { font-size: 16px; margin-top: 2px; }\n  .sc-card-badge { font-size: 10px; }\n  .sc-card-icon.is-ok, .sc-card-badge.is-ok { color: #10b981; }\n  .sc-card-icon.is-bad, .sc-card-badge.is-bad { color: var(--red-text); }\n  .sc-input { width: 100%; background: rgba(255,255,255,0.05); border: 1px solid var(--border-glass); border-radius: 12px; padding: 12px 15px; color: var(--text-main); font-size: 14px; outline: none; }\n  .sc-input.needs-attention { border-color: rgba(245,158,11,0.3); }\n  .sc-pin-state { font-weight: 700; font-size: 14px; }\n  .sc-pin-state.is-ok { color: #10b981; }\n  .sc-pin-state.is-bad { color: var(--red-text); }\n  .sc-pin-icon { font-size: 30px; flex-shrink: 0; }\n  .sc-pin-icon.is-ok { color: #10b981; }\n  .sc-pin-icon.is-idle { color: var(--text-muted); }\n  .sc-device { background: rgba(255,255,255,0.03); border-radius: 14px; padding: 15px; margin-bottom: 12px; border: 1px solid var(--border-glass); }\n  .sc-device.is-current { border-color: rgba(16,185,129,0.3); }\n\n  /* ==================== Safety Score card + Checklist — fixed light surface, স্ক্রিনশট অনুযায়ী ==================== */\n  /* সাইটের ডার্ক-গ্রিন থিম টোকেন (--bg-card, --border-glass, --text-main ইত্যাদি)\n     ব্যবহার করে — আগে এই কার্ডগুলো #fff হার্ডকোড করা ছিল, যেটা সাইটের বাকি\n     অংশের সাথে না মিলে আলাদা \"সাদা\" প্যাচের মতো দেখাচ্ছিল। */\n  .sc-score-card { background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 20px; padding: 20px; display: flex; align-items: center; gap: 16px; margin-bottom: 16px; }\n  .sc-gauge { width: 92px; height: 92px; border-radius: 50%; flex-shrink: 0; display: flex; align-items: center; justify-content: center; background: conic-gradient(var(--text-accent) calc(var(--sc-pct) * 1%), rgba(255,255,255,0.08) 0); }\n  .sc-gauge-inner { width: 72px; height: 72px; border-radius: 50%; background: var(--bg-surface-elevated); display: flex; align-items: center; justify-content: center; font-size: 20px; font-weight: 800; color: var(--text-main); }\n  .sc-gauge-inner span { font-size: 12px; font-weight: 700; margin-left: 2px; }\n  .sc-score-body { flex: 1; min-width: 0; }\n  .sc-score-title { display: flex; align-items: center; gap: 6px; font-size: 15px; font-weight: 800; color: var(--text-main); flex-wrap: wrap; }\n  .sc-score-title .lvl-low { color: var(--red-text); }\n  .sc-score-title .lvl-medium { color: var(--warning); }\n  .sc-score-title .lvl-high { color: var(--green); }\n  .sc-bolt { font-size: 13px; }\n  .sc-bolt.is-on.lvl-low { color: var(--red-text); }\n  .sc-bolt.is-on.lvl-medium { color: var(--warning); }\n  .sc-bolt.is-on.lvl-high { color: var(--green); }\n  .sc-bolt.is-off { color: rgba(255,255,255,0.15); }\n  .sc-score-meta { color: var(--text-muted); font-size: 12.5px; margin-top: 6px; line-height: 1.6; }\n  .sc-warning-banner { color: var(--red-text); font-weight: 800; font-size: 14px; text-align: center; padding: 4px 10px 16px; line-height: 1.6; }\n  .sc-checklist { background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 20px; overflow: hidden; margin-bottom: 20px; }\n  .sc-check-row { display: flex; align-items: center; gap: 14px; padding: 16px 18px; border-bottom: 1px solid var(--border-glass); text-decoration: none; }\n  .sc-check-row:last-child { border-bottom: none; }\n  .sc-check-icon { font-size: 22px; width: 32px; text-align: center; flex-shrink: 0; color: var(--text-muted); }\n  .sc-check-icon.is-ok { color: var(--green); }\n  .sc-check-body { flex: 1; min-width: 0; }\n  .sc-check-title { display: flex; align-items: center; gap: 6px; font-size: 14.5px; font-weight: 800; color: var(--text-main); }\n  .sc-check-badge { font-size: 13px; }\n  .sc-check-badge.is-bad { color: var(--red-text); }\n  .sc-check-badge.is-ok { color: var(--green); }\n  .sc-check-sub { color: var(--text-muted); font-size: 12.5px; margin-top: 3px; }\n  .sc-check-chevron { color: var(--text-muted); font-size: 14px; flex-shrink: 0; }\n</style>\n\n<div class=\"container ix71-1\">\n  <div class=\"im72-1\">\n    <a class=\"ix71-2\" href=\"";
out += &(esc(&json!(if is_detail { "/profile/security" } else { "/profile" })));
out += "\">\n      <i class=\"fas fa-chevron-left\"></i>\n    </a>\n    <h1 class=\"ix71-3\">";
out += &(te("security_center"));
out += "</h1>\n  </div>\n\n  ";
out += &inc(root, &l, lang, stamp, "flash", json!({}));
out += "\n  ";
if truthy(get(&l, "resetHoldMessage")) {
out += "<div class=\"alert alert-error\" role=\"status\" data-reset-hold>";
out += &(esc(get(&l, "resetHoldMessage")));
out += "</div>";
}
out += "\n\n  ";
out += "\n";
if !is_detail {
out += "\n<!-- ==================== Safety Score + Checklist — নিরাপত্তা শতাংশ ও উন্নতির তালিকা ==================== -->\n  ";
out += "\n  <style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">\n    /* স্কোর অনুযায়ী গেজের পূরণ — শতাংশ প্রতি রিকোয়েস্টে বদলায় বলে ক্লাসে না রেখে\n       এই ছোট nonce ব্লকে; ইনলাইন style=\"...\" অ্যাট্রিবিউট নয়, তাই CSP ratchet অক্ষত থাকে। */\n    #sc-gauge-fill { background: conic-gradient(var(--text-accent) ";
out += &(esc(&json!(num_str(sc_score))));
out += "%, rgba(255,255,255,0.08) 0); }\n  </style>\n  <div class=\"sc-score-card\">\n    <div id=\"sc-gauge-fill\" class=\"sc-gauge\">\n      <div class=\"sc-gauge-inner\">";
out += &(esc(&json!(num_str(sc_score))));
out += "<span>%</span></div>\n    </div>\n    <div class=\"sc-score-body\">\n      <div class=\"sc-score-title\">\n        ";
out += &(te("sec_safety_score"));
out += ": <span class=\"lvl-";
out += &(esc(&json!(sc_level)));
out += "\">";
out += &(esc(&json!(sc_level_label)));
out += "</span>\n        ";
for b in 1..=5 {
out += "\n          <i class=\"fas fa-bolt sc-bolt ";
out += &(esc(&json!(if b <= sc_bolts { format!("is-on lvl-{sc_level}") } else { "is-off".into() })));
out += "\"></i>\n        ";
}
out += "\n      </div>\n      <div class=\"sc-score-meta\">\n        ";
out += &(te("sec_last_login_ip"));
out += ": ";
out += &(esc(&json!(if truthy(get(get(&l, "lastLogin"), "ip")) { text(get(get(&l, "lastLogin"), "ip")) } else { "—".into() })));
out += "<br>\n        ";
out += &(te("sec_last_login_time"));
out += ": ";
out += &(esc(&json!(if truthy(get(get(&l, "lastLogin"), "created_at")) { locale_date(get(&l, "lastLogin").get("created_at"), en) } else { "—".into() })));
out += "\n      </div>\n    </div>\n  </div>\n\n  ";
if sc_score < 80.0 {
out += "\n    <div class=\"sc-warning-banner\">";
out += &(te("sec_improve_warning"));
out += "</div>\n  ";
}
out += "\n\n  <div class=\"sc-checklist\">\n    ";
for (it_icon, it_ok, it_label, it_sub, it_kind, it_target) in &checklist { let (it_ok, it_kind, it_target) = (*it_ok, *it_kind, *it_target);
out += "\n      ";
if it_kind == "tab" {
out += "\n        <a href=\"/profile/security/";
out += &(esc(&json!(it_target)));
out += "\" class=\"sc-check-row\"";
out += if it_target == "personal" { " data-pm=\"security-personal\"" } else { "" };
out += ">\n      ";
} else {
out += "\n        <a href=\"";
out += &(esc(&json!(it_target)));
out += "\" class=\"sc-check-row\">\n      ";
}
out += "\n        <i class=\"fas ";
out += &(esc(&json!(it_icon)));
out += " sc-check-icon ";
out += &(esc(&json!(if it_ok { "is-ok" } else { "" })));
out += "\"></i>\n        <div class=\"sc-check-body\">\n          <div class=\"sc-check-title\">\n            ";
out += &(esc(&json!(it_label)));
out += "\n            <i class=\"fas ";
out += &(esc(&json!(if it_ok { "fa-circle-check" } else { "fa-circle-exclamation" })));
out += " sc-check-badge ";
out += &(esc(&json!(if it_ok { "is-ok" } else { "is-bad" })));
out += "\"></i>\n          </div>\n          <div class=\"sc-check-sub\">";
out += &(esc(&json!(it_sub)));
out += "</div>\n        </div>\n        <i class=\"fas fa-chevron-right sc-check-chevron\"></i>\n      </a>\n    ";
}
out += "\n    <a href=\"/logout\" class=\"sc-check-row\" data-confirm=\"";
out += &(te("auth_logout_confirm_body"));
out += "\" data-confirm-danger data-confirm-ok=\"";
out += &(te("auth_logout_confirm_button"));
out += "\">\n      <i class=\"fas fa-power-off sc-check-icon\"></i>\n      <div class=\"sc-check-body\">\n        <div class=\"sc-check-title\">";
out += &(te("sec_logout_title"));
out += "</div>\n        <div class=\"sc-check-sub\">";
out += &(te("sec_logout_desc"));
out += "</div>\n      </div>\n      <i class=\"fas fa-chevron-right sc-check-chevron\"></i>\n    </a>\n  </div>\n\n  ";
}
out += "\n\n";
if is_detail {
out += "\n<!-- ট্যাব বার সরানো: প্রতিটি অপশন নিজস্ব পেজে খোলে, অন্য ফিচারের ট্যাব দেখায় না -->\n  <!-- Personal Information Tab -->\n  <div id=\"tab-personal\" class=\"sec-content ";
out += &(esc(&json!(if active_tab == "personal" { "active-tab" } else { "" })));
out += "\">\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-8\">\n        <i class=\"fas fa-id-card\"></i> ";
out += &(te("personal_info"));
out += "\n      </h3>\n      <a class=\"pm-btn pm-btn-gold pm-wide pm-only\" href=\"/profile/security/personal\" data-pm=\"security-personal\">";
out += &(te("update_info"));
out += "</a>\n      <form class=\"im72-4 pm-old\" action=\"/profile/update-personal\" method=\"POST\">\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("username_fixed"));
out += "</label>\n          <input class=\"dz71-4\" type=\"text\" value=\"";
out += &(esc(get(user, "username")));
out += "\" disabled>\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("email"));
out += "</label>\n          <input class=\"dz71-4\" type=\"email\" value=\"";
out += &(esc(get(user, "email")));
out += "\" disabled>\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("full_name"));
out += "</label>\n          <input type=\"text\" name=\"full_name\" value=\"";
out += &(esc(&json!(or(get(user, "full_name"), ""))));
out += "\" placeholder=\"";
out += &(te("full_name_placeholder"));
out += "\" class=\"sc-input ";
out += &(esc(&json!(if truthy(get(user, "full_name")) { "" } else { "needs-attention" })));
out += "\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("phone"));
out += "</label>\n          <input class=\"dz71-5\" type=\"text\" name=\"phone\" value=\"";
out += &(esc(&json!(or(get(user, "phone"), ""))));
out += "\" placeholder=\"01XXXXXXXXX\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("current_password"));
out += "</label>\n          <input class=\"dz71-5\" type=\"password\" name=\"current_password\" autocomplete=\"current-password\">\n        </div>\n        <button type=\"submit\" class=\"btn btn-primary ix71-10\">";
out += &(te("update_info"));
out += "</button>\n      </form>\n    </div>\n  </div>\n\n  <!-- Bank Card Tab -->\n  <div id=\"tab-bank\" class=\"sec-content ";
out += &(esc(&json!(if active_tab == "bank" { "active-tab" } else { "" })));
out += "\">\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-8\">\n        <i class=\"fas fa-credit-card\"></i> ";
out += &(te("bank_cards_wallets"));
out += "\n      </h3>\n      ";
if truthy(get(&l, "bankCards")) && !bank_cards.is_empty() {
out += "\n        ";
for card in &bank_cards {
out += "\n          <div class=\"ix71-11\">\n            <div>\n              <div class=\"dz71-7\">";
out += &(esc(get(card, "bank_name")));
out += "</div>\n              <div class=\"dz71-8\">";
out += &(esc(get(card, "account_number")));
out += "</div>\n            </div>\n            <form action=\"/profile/delete-bank-card/";
out += &(esc(get(card, "id")));
out += "\" method=\"POST\" data-confirm=\"";
out += &(te("delete_card_confirm"));
out += "\" data-confirm-danger>\n              <button class=\"dz71-9\" type=\"submit\">\n                <i class=\"fas fa-trash-alt\"></i>\n              </button>\n            </form>\n          </div>\n        ";
}
out += "\n      ";
} else if truthy(get(&l, "loadError")) {
out += "\n        <div role=\"alert\" class=\"data-load-error-box\">\n          <i class=\"fas fa-triangle-exclamation\"></i>\n          <p>";
out += &(te("cards_load_error"));
out += "</p>\n        </div>\n      ";
} else {
out += "\n        <div class=\"ix71-12\">\n          <i class=\"fas fa-university dz71-10\"></i>\n          <p class=\"dz71-11\">";
out += &(te("no_cards_msg"));
out += "</p>\n        </div>\n      ";
}
out += "\n\n      <!-- Add Card Form -->\n      <div class=\"ix71-13\">\n        <h4 class=\"ix71-14\">";
out += &(te("add_new_card"));
out += "</h4>\n        <a class=\"pm-btn pm-btn-gold pm-wide pm-only\" href=\"/profile/security/bank\" data-pm=\"security-card-add\">";
out += &(te("add_new_card"));
out += "</a>\n        <form class=\"im72-5 pm-old\" action=\"/profile/add-bank-card\" method=\"POST\">\n          <input type=\"hidden\" name=\"wallet_kind\" value=\"ewallet\">\n          <select class=\"ix71-15\" name=\"bank_name\" required>\n            <option class=\"ix71-16\" value=\"\">";
out += &(te("select_payment_method"));
out += "</option>\n            <option class=\"ix71-16\" value=\"bKash\">bKash</option>\n            <option class=\"ix71-16\" value=\"Nagad\">Nagad</option>\n            <option class=\"ix71-16\" value=\"Rocket\">Rocket</option>\n            <option class=\"ix71-16\" value=\"Bank Account\">";
out += &(te("ui_local_bank"));
out += "</option>\n          </select>\n          <input class=\"dz71-5\" type=\"text\" name=\"account_number\" placeholder=\"";
out += &(te("account_number_placeholder_alt"));
out += "\" required>\n          <button type=\"submit\" class=\"btn btn-secondary dz71-12\">";
out += &(te("add_card_btn"));
out += "</button>\n        </form>\n      </div>\n    </div>\n  </div>\n\n  <!-- Security Tab -->\n  <div id=\"tab-security\" class=\"sec-content ";
out += &(esc(&json!(if active_tab == "security" { "active-tab" } else { "" })));
out += "\">\n\n    <!-- ==================== Email Verification কার্ড ==================== -->\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-17\">\n        <i class=\"fas fa-envelope-circle-check\"></i> ";
out += &(te("sec_email_verification"));
out += "\n      </h3>\n      <p class=\"dz71-13\">";
out += &(te("sec_verify_email_desc"));
out += "</p>\n\n      <div class=\"ix71-18\">\n        <div class=\"im72-3\">\n          <div class=\"dz71-14\">";
out += &(esc(&json!(or(get(user, "email"), &t("sec_no_email_on_account")))));
out += "</div>\n          ";
if !truthy(email_status) || !truthy(get(email_status, "hasEmail")) {
out += "\n            <div class=\"dz71-15\"><i class=\"fas fa-circle-minus\"></i> ";
out += &(te("sec_not_applicable"));
out += "</div>\n          ";
} else if truthy(get(email_status, "verified")) {
out += "\n            <div class=\"dz71-16\"><i class=\"fas fa-circle-check\"></i> ";
out += &(te("sec_verified"));
out += "</div>\n          ";
} else {
out += "\n            <div class=\"dz71-17\"><i class=\"fas fa-circle-xmark\"></i> ";
out += &(te("sec_not_verified"));
out += "</div>\n          ";
}
out += "\n        </div>\n        ";
if truthy(email_status) && truthy(get(email_status, "hasEmail")) && !truthy(get(email_status, "verified")) {
out += "\n          <form method=\"POST\" action=\"/resend-verification\">\n            <button type=\"submit\" class=\"btn btn-primary ix71-19\">";
out += &(te("sec_resend"));
out += "</button>\n          </form>\n        ";
}
out += "\n      </div>\n\n      ";
if !truthy(email_status) || !truthy(get(email_status, "hasEmail")) {
out += "\n        <form method=\"POST\" action=\"/profile/add-email\" class=\"ix71-21\">\n          <input type=\"email\" name=\"email\" class=\"dz71-4 ix71-22\" placeholder=\"";
out += &(te("profile_add_email_placeholder"));
out += "\"\n                 autocomplete=\"email\" required>\n          <button type=\"submit\" class=\"btn btn-primary\">";
out += &(te("profile_add_email_btn"));
out += "</button>\n        </form>\n      ";
}
out += "\n    </div>\n\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-8\">\n        <i class=\"fas fa-lock\"></i> ";
out += &(te("change_password_title"));
out += "\n      </h3>\n      <a class=\"pm-btn pm-btn-gold pm-wide pm-only\" href=\"/profile/security/login-password\" data-pm=\"security-password\">";
out += &(te("change_password_title"));
out += "</a>\n      <form class=\"im72-4 pm-old\" action=\"/profile/change-password\" method=\"POST\">\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("current_password"));
out += "</label>\n          <input class=\"ix71-15\" type=\"password\" name=\"currentPassword\" required>\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("new_password"));
out += "</label>\n          <input class=\"ix71-15\" type=\"password\" name=\"newPassword\" required>\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("confirm_new_password"));
out += "</label>\n          <input class=\"ix71-15\" type=\"password\" name=\"confirmPassword\" required>\n        </div>\n        <button type=\"submit\" class=\"btn btn-primary ix71-10\">";
out += &(te("change_password_btn"));
out += "</button>\n      </form>\n    </div>\n\n    <!-- ==================== Withdraw PIN কার্ড ==================== -->\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-17\">\n        <i class=\"fas fa-shield-alt\"></i> ";
out += &(te("withdraw_pin_title"));
out += "\n      </h3>\n      <p class=\"dz71-13\">";
out += &(te("withdraw_pin_subtitle"));
out += "</p>\n\n      <!-- Status -->\n      <div class=\"ix71-20\">\n        <div>\n          <div class=\"dz71-14\">";
out += &(te("withdraw_pin_status"));
out += "</div>\n          <div class=\"sc-pin-state ";
out += &(esc(&json!(if pin_on { "is-ok" } else { "is-bad" })));
out += "\">\n            <i class=\"fas ";
out += &(esc(&json!(if pin_on { "fa-circle-check" } else { "fa-circle-xmark" })));
out += "\"></i>\n            ";
out += &(esc(&json!(if pin_on { t("pin_configured") } else { t("pin_not_configured") })));
out += "\n          </div>\n          <div class=\"dz71-18\">\n            ";
out += &(te("pin_last_changed"));
out += ":\n            ";
out += &(esc(&json!(if truthy(pin) && truthy(get(pin, "updatedAt")) { us_date(pin.get("updatedAt"), false) } else { t("pin_never_changed") })));
out += "\n          </div>\n          ";
if truthy(pin) && truthy(get(pin, "locked")) {
out += "\n            <div class=\"dz71-19\">\n              <i class=\"fas fa-lock\"></i> ";
out += &(te("pin_locked_msg"));
out += "\n              (";
out += &(esc(&json!(num_str(((if truthy(get(pin, "remainingMs")) { js_num(pin.get("remainingMs")) } else { 0.0 }) / 60000.0).ceil().max(1.0)))));
out += " ";
out += &(te("sec_min_left"));
out += ")\n            </div>\n          ";
}
out += "\n        </div>\n        <i class=\"fas fa-shield-halved sc-pin-icon ";
out += &(esc(&json!(if pin_on { "is-ok" } else { "is-idle" })));
out += "\"></i>\n      </div>\n\n      ";
out += "\n      <noscript><style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">";
out += if pin_on { "#pinFormchange, #pinFormreset" } else { "#pinFormcreate" };
out += " { display: flex; } #pinToggleBtn-create, #pinToggleBtn-change, #pinToggleBtn-reset { display: none; }</style></noscript>\n\n      <!-- Action Buttons -->\n      <div class=\"im72-6\">\n        ";
if !pin_on {
out += "\n          <button type=\"button\" data-pin-form=\"create\" id=\"pinToggleBtn-create\" data-pm=\"security-pin-create\" data-pm-inline=\"pinFormcreate\" class=\"btn btn-primary dz71-20\">";
out += &(te("create_pin_btn"));
out += "</button>\n        ";
} else {
out += "\n          <button type=\"button\" data-pin-form=\"change\" id=\"pinToggleBtn-change\" data-pm=\"security-pin-change\" data-pm-inline=\"pinFormchange\" class=\"btn btn-primary dz71-20\">";
out += &(te("change_pin_btn"));
out += "</button>\n          <button type=\"button\" data-pin-form=\"reset\" id=\"pinToggleBtn-reset\" data-pm=\"security-pin-reset\" data-pm-inline=\"pinFormreset\" class=\"btn btn-secondary dz71-21\">";
out += &(te("reset_pin_btn"));
out += "</button>\n        ";
}
out += "\n      </div>\n\n      <p class=\"dz71-22\"><i class=\"fas fa-circle-info\"></i> ";
out += &(te("pin_rules_hint"));
out += "</p>\n\n      <!-- Create PIN Form -->\n      <form class=\"dz71-23\" id=\"pinFormcreate\" action=\"/profile/withdraw-pin/create\" method=\"POST\" data-pin-submit>\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
out += "\">\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("new_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"pin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("confirm_new_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"confirmPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div class=\"im72-7\">\n          <button type=\"submit\" class=\"btn btn-primary pin-submit-btn ix71-22\">";
out += &(te("create_pin_btn"));
out += "</button>\n          <button class=\"dz71-24\" type=\"button\" data-pin-cancel>";
out += &(te("cancel_btn"));
out += "</button>\n        </div>\n      </form>\n\n      <!-- Change PIN Form -->\n      <form class=\"dz71-23\" id=\"pinFormchange\" action=\"/profile/withdraw-pin/change\" method=\"POST\" data-pin-submit>\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
out += "\">\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("current_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"currentPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("new_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"newPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("confirm_new_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"confirmNewPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div class=\"im72-7\">\n          <button type=\"submit\" class=\"btn btn-primary pin-submit-btn ix71-22\">";
out += &(te("change_pin_btn"));
out += "</button>\n          <button class=\"dz71-24\" type=\"button\" data-pin-cancel>";
out += &(te("cancel_btn"));
out += "</button>\n        </div>\n      </form>\n\n      <!-- Reset PIN Form (PIN ভুলে গেলে — অ্যাকাউন্ট পাসওয়ার্ড দিয়ে যাচাই) -->\n      <form class=\"dz71-23\" id=\"pinFormreset\" action=\"/profile/withdraw-pin/reset\" method=\"POST\" data-pin-submit>\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
out += "\">\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("account_password"));
out += "</label>\n          <input class=\"ix71-15\" type=\"password\" name=\"accountPassword\" required autocomplete=\"off\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("new_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"newPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div>\n          <label class=\"ix71-9\">";
out += &(te("confirm_new_pin"));
out += "</label>\n          <input class=\"ix71-21\" type=\"password\" name=\"confirmNewPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n        </div>\n        <div class=\"im72-7\">\n          <button type=\"submit\" class=\"btn btn-primary pin-submit-btn dz71-25\">";
out += &(te("reset_pin_btn"));
out += "</button>\n          <button class=\"dz71-24\" type=\"button\" data-pin-cancel>";
out += &(te("cancel_btn"));
out += "</button>\n        </div>\n      </form>\n    </div>\n  </div>\n\n  <!-- Devices Tab -->\n  <div id=\"tab-devices\" class=\"sec-content ";
out += &(esc(&json!(if active_tab == "devices" { "active-tab" } else { "" })));
out += "\">\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-17\">\n        <i class=\"fas fa-mobile-screen-button\"></i> ";
out += &(te("active_devices_title"));
out += "\n      </h3>\n      <p class=\"dz71-13\">";
out += &(te("active_devices_subtitle"));
out += "</p>\n\n      ";
if truthy(get(&l, "activeSessions")) && !sessions.is_empty() {
out += "\n        ";
for d in &sessions {
out += "\n          <div class=\"sc-device ";
out += &(esc(&json!(if truthy(get(d, "is_current")) { "is-current" } else { "" })));
out += "\">\n            <div class=\"im72-8\">\n              <div class=\"im72-9\">\n                <div class=\"im72-10\">\n                  <span class=\"ix71-23\"><i class=\"fas ";
out += &(esc(&json!(match get(d, "device_type").as_str() { Some("Mobile") => "fa-mobile-screen", Some("Tablet") => "fa-tablet-screen-button", _ => "fa-desktop" })));
out += "\"></i> ";
out += &(esc(get(d, "device_name")));
out += "</span>\n                  ";
if truthy(get(d, "is_current")) {
out += "<span class=\"ix71-24\">";
out += &(te("current_device_badge"));
out += "</span>";
}
out += "\n                  ";
if truthy(get(d, "is_new_device")) {
out += "<span class=\"ix71-25\">";
out += &(te("new_device_badge"));
out += "</span>";
}
out += "\n                </div>\n                <div class=\"dz71-18\">";
out += &(esc(get(d, "ip")));
out += "</div>\n                <div class=\"dz71-26\">";
out += &(te("device_last_active"));
out += ": ";
out += &(esc(&json!(locale_date(d.get("last_activity"), get(&l, "lang").as_str() != Some("bn")))));
out += "</div>\n              </div>\n              ";
if !truthy(get(d, "is_current")) {
out += "\n                <form method=\"POST\" action=\"/profile/devices/";
out += &(esc(get(d, "id")));
out += "/logout\" data-confirm=\"";
out += &(te("logout_device_confirm"));
out += "\" data-confirm-danger>\n                  <button class=\"dz71-27\" type=\"submit\">";
out += &(te("logout_this_device"));
out += "</button>\n                </form>\n              ";
}
out += "\n            </div>\n          </div>\n        ";
}
out += "\n      ";
} else {
out += "\n        <div class=\"dz71-28\">";
out += &(te("no_active_devices"));
out += "</div>\n      ";
}
out += "\n\n      ";
if truthy(get(&l, "activeSessions")) && sessions.iter().any(|d| !truthy(get(d, "is_current"))) {
out += "\n        <a class=\"pm-btn pm-btn-gold pm-wide pm-only\" href=\"/profile/security/devices\" data-pm=\"security-devices\">";
out += &(te("logout_all_other_devices"));
out += "</a>\n        <form class=\"dz71-29 pm-old\" method=\"POST\" action=\"/profile/devices/logout-all-others\" data-confirm=\"";
out += &(te("logout_all_confirm"));
out += "\">\n          <button class=\"dz71-30\" type=\"submit\"><i class=\"fas fa-right-from-bracket\"></i> ";
out += &(te("logout_all_other_devices"));
out += "</button>\n        </form>\n      ";
}
out += "\n    </div>\n\n    <div class=\"ix71-7\">\n      <div class=\"im72-11\">\n        <h3 class=\"ix71-26\">\n          <i class=\"fas fa-clock-rotate-left\"></i> ";
out += &(te("recent_login_activity"));
out += "\n        </h3>\n        <a class=\"ix71-27\" href=\"/profile/login-history\" data-pm=\"login-history\">";
out += &(te("view_full_login_history"));
out += " <i class=\"fas fa-chevron-right\"></i></a>\n      </div>\n      ";
if truthy(get(&l, "recentLogins")) && !recent_logins.is_empty() {
out += "\n        ";
for lg in &recent_logins {
out += "\n          <div class=\"ix71-28\">\n            <div>\n              <div class=\"dz71-31\">";
out += &(esc(get(lg, "browser")));
out += " · ";
out += &(esc(get(lg, "os")));
out += " ";
if truthy(get(lg, "is_new_device")) {
out += "<span class=\"ix71-29\">• ";
out += &(te("new_device_badge"));
out += "</span>";
}
out += "</div>\n              <div class=\"dz71-2\">";
out += &(esc(get(lg, "ip")));
out += "</div>\n            </div>\n            <div class=\"dz71-32\">";
out += &(esc(&json!(locale_date(lg.get("created_at"), get(&l, "lang").as_str() != Some("bn")))));
out += "</div>\n          </div>\n        ";
}
out += "\n      ";
} else {
out += "\n        <div class=\"dz71-33\">";
out += &(te("no_login_history"));
out += "</div>\n      ";
}
out += "\n    </div>\n\n    ";
if l.get("recentActivity").is_some() && !recent_activity.is_empty() {
out += "\n    <div class=\"ix71-7\">\n      <h3 class=\"ix71-30\">\n        <i class=\"fas fa-list-check\"></i> ";
out += &(te("sec_recent_activity"));
out += "\n      </h3>\n      ";
for a in &recent_activity {
    let (icon, label) = match get(a, "kind").as_str() {
        Some("login") => ("fa-right-to-bracket", t("sec_activity_login")),
        Some("deposit") => ("fa-plus-circle", t("sec_activity_deposit")),
        Some("withdraw") => ("fa-hand-holding-usd", t("sec_activity_withdraw")),
        Some("vip_upgrade") => ("fa-crown", t("sec_activity_vip_upgrade")),
        Some("reward_claim") => ("fa-gift", t("sec_activity_reward_claim")),
        _ => ("fa-circle-info", t("sec_activity_generic")),
    };
out += "\n      <div class=\"ix71-31\">\n        <span class=\"ix71-32\"><i class=\"fas ";
out += &(esc(&json!(icon)));
out += "\"></i></span>\n        <span class=\"ix71-33\">";
out += &(esc(&json!(label)));
if truthy(get(a, "amount")) {
out += " — ৳";
out += &(esc(&json!(locale_num(Some(&json!(js_num(a.get("amount")))), get(&l, "lang").as_str() != Some("bn")))));
}
out += "</span>\n        <span class=\"ix71-34\">";
out += &(esc(&json!(short_dt(a.get("created_at")))));
out += "</span>\n      </div>\n      ";
}
out += "\n    </div>\n    ";
}
out += "\n  </div>\n\n</div>\n\n\n<style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz71-1 { color: var(--text-main); font-size: 12px; font-weight: 700; display: flex; align-items: center; gap: 6px; }\n  .dz71-2 { color: var(--text-muted); font-size: 11px; margin-top: 3px; }\n  .dz71-3 { flex: 1; padding: 10px; border-radius: 8px; border: none; font-size: 13px; font-weight: 700; cursor: pointer; transition: 0.3s; }\n  .dz71-4 { width: 100%; background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.1); border-radius: 12px; padding: 12px 15px; color: var(--text-muted); font-size: 14px; }\n  .ix71-21 { margin-top: 12px; display: flex; gap: 8px; flex-wrap: wrap; }\n  .ix71-22 { flex: 1; min-width: 200px; }\n  .dz71-5 { width: 100%; background: rgba(255,255,255,0.05); border: 1px solid var(--border-glass); border-radius: 12px; padding: 12px 15px; color: var(--text-main); font-size: 14px; outline: none; }\n  .dz71-6 { display: none; }\n  /* এখন ট্যাব সিলেকশন সার্ভার-সাইডে (activeTab) ঠিক হয়, তাই ভিজিবিলিটিও\n     সার্ভার-রেন্ডারড ক্লাসে — .active-tab না থাকলে হাইড, থাকলে শো। */\n  .sec-content { display: none; }\n  .sec-content.active-tab { display: block; }\n  .sec-tab { text-decoration: none; display: flex; align-items: center; justify-content: center; }\n  .dz71-7 { color: var(--text-main); font-size: 14px; font-weight: 600; }\n  .dz71-8 { color: var(--text-muted); font-size: 12px; }\n  .dz71-9 { background: rgba(239, 68, 68, 0.1); border: none; width: 32px; height: 32px; border-radius: 8px; color: var(--red-text); cursor: pointer; }\n  .dz71-10 { font-size: 40px; color: var(--text-muted); margin-bottom: 15px; }\n  .dz71-11 { color: var(--text-muted); font-size: 13px; }\n  .dz71-12 { margin-top: 5px; border-radius: 12px; padding: 14px; font-weight: 800; background: var(--grad-gold); color: #000; }\n  .dz71-13 { color: var(--text-muted); font-size: 12px; margin-bottom: 18px; }\n  .dz71-14 { color: var(--text-muted); font-size: 12px; margin-bottom: 4px; }\n  .dz71-15 { font-weight: 700; font-size: 14px; color: var(--text-muted); }\n  .dz71-16 { font-weight: 700; font-size: 14px; color: #10b981; }\n  .dz71-17 { font-weight: 700; font-size: 14px; color: var(--red-text); }\n  .dz71-18 { color: var(--text-muted); font-size: 11px; margin-top: 6px; }\n  .dz71-19 { color: var(--red-text); font-size: 11px; margin-top: 6px; font-weight: 700; }\n  .dz71-20 { flex: 1; min-width: 130px; border-radius: 12px; padding: 12px; font-weight: 800; }\n  .dz71-21 { flex: 1; min-width: 130px; border-radius: 12px; padding: 12px; font-weight: 800; background: var(--grad-gold); color: #000; }\n  .dz71-22 { color: var(--text-muted); font-size: 11px; margin-bottom: 15px; }\n  .dz71-23 { display: none; flex-direction: column; gap: 15px; }\n  .dz71-24 { flex: 0 0 auto; padding: 14px 18px; border-radius: 12px; font-weight: 700; background: rgba(255,255,255,0.05); color: var(--text-muted); border: 1px solid var(--border-glass); cursor: pointer; }\n  .dz71-25 { flex: 1; border-radius: 12px; padding: 14px; font-weight: 800; background: var(--grad-gold); color: #000; }\n  .dz71-26 { color: var(--text-muted); font-size: 11px; margin-top: 2px; }\n  .dz71-27 { background: rgba(239,68,68,0.1); border: none; color: var(--red-text); padding: 8px 12px; border-radius: 10px; font-size: 11px; font-weight: 700; cursor: pointer; white-space: nowrap; }\n  .dz71-28 { text-align: center; padding: 30px 0; color: var(--text-muted); font-size: 13px; }\n  .dz71-29 { margin-top: 10px; }\n  .dz71-30 { width: 100%; background: rgba(239,68,68,0.1); border: 1px solid rgba(239,68,68,0.3); color: var(--red-text); padding: 12px; border-radius: 12px; font-size: 13px; font-weight: 800; cursor: pointer; }\n  .dz71-31 { color: var(--text-main); font-size: 13px; font-weight: 600; }\n  .dz71-32 { color: var(--text-muted); font-size: 11px; text-align: right; }\n  .dz71-33 { text-align: center; padding: 20px 0; color: var(--text-muted); font-size: 13px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix71-1 { padding: 16px; padding-bottom: 100px; }\n  .ix71-2 { color: var(--text-main); text-decoration: none; width: 40px; height: 40px; background: rgba(255,255,255,0.05); border-radius: 50%; display: flex; align-items: center; justify-content: center; }\n  .ix71-3 { color: var(--text-main); font-size: 20px; font-weight: 800; letter-spacing: 0.5px; }\n  .ix71-4 { background: var(--bg-card); border-radius: 20px; padding: 18px; border: 1px solid var(--border-glass); margin-bottom: 20px; }\n  .ix71-5 { color: var(--text-accent); font-size: 14px; margin: 0 0 14px; display: flex; align-items: center; gap: 8px; }\n  .ix71-6 { display: flex; gap: 10px; margin-bottom: 20px; background: rgba(255,255,255,0.03); padding: 5px; border-radius: 12px; border: 1px solid var(--border-glass); }\n  .ix71-7 { background: var(--bg-card); border-radius: 20px; padding: 25px; border: 1px solid var(--border-glass); margin-bottom: 20px; }\n  .ix71-8 { color: var(--text-accent); font-size: 16px; margin-bottom: 20px; display: flex; align-items: center; gap: 10px; }\n  .ix71-9 { color: var(--text-muted); font-size: 12px; display: block; margin-bottom: 8px; }\n  .ix71-10 { margin-top: 10px; border-radius: 12px; padding: 14px; font-weight: 800; }\n  .ix71-11 { background: rgba(255,255,255,0.03); border-radius: 12px; padding: 15px; margin-bottom: 12px; display: flex; justify-content: space-between; align-items: center; }\n  .ix71-12 { text-align: center; padding: 40px 20px; background: rgba(255,255,255,0.02); border-radius: 16px; margin-bottom: 25px; border: 1px dashed var(--border-glass); }\n  .ix71-13 { border-top: 1px solid var(--border-glass); padding-top: 25px; }\n  .ix71-14 { color: var(--text-main); font-size: 14px; margin-bottom: 15px; }\n  .ix71-15 { width: 100%; background: rgba(255,255,255,0.05); border: 1px solid var(--border-glass); border-radius: 12px; padding: 12px 15px; color: var(--text-main); font-size: 14px; outline: none; }\n  .ix71-16 { background: #121212; }\n  .ix71-17 { color: var(--text-accent); font-size: 16px; margin-bottom: 6px; display: flex; align-items: center; gap: 10px; }\n  .ix71-18 { display: flex; justify-content: space-between; align-items: center; background: rgba(255,255,255,0.03); border-radius: 12px; padding: 15px; gap: 12px; }\n  .ix71-19 { border-radius: 10px; padding: 10px 16px; font-weight: 800; font-size: 12px; white-space: nowrap; }\n  .ix71-20 { display: flex; justify-content: space-between; align-items: center; background: rgba(255,255,255,0.03); border-radius: 12px; padding: 15px; margin-bottom: 20px; gap: 12px; }\n  .ix71-21 { width: 100%; background: rgba(255,255,255,0.05); border: 1px solid var(--border-glass); border-radius: 12px; padding: 12px 15px; color: var(--text-main); font-size: 16px; outline: none; letter-spacing: 6px; text-align: center; }\n  .ix71-22 { flex: 1; border-radius: 12px; padding: 14px; font-weight: 800; }\n  .ix71-23 { color: var(--text-main); font-size: 14px; font-weight: 700; }\n  .ix71-24 { background: rgba(16,185,129,0.15); color: #10b981; font-size: 10px; font-weight: 800; padding: 2px 8px; border-radius: 20px; }\n  .ix71-25 { background: rgba(245,158,11,0.15); color: var(--text-accent); font-size: 10px; font-weight: 800; padding: 2px 8px; border-radius: 20px; }\n  .ix71-26 { color: var(--text-accent); font-size: 16px; display: flex; align-items: center; gap: 10px; margin: 0; }\n  .ix71-27 { color: var(--text-muted); font-size: 12px; text-decoration: none; }\n  .ix71-28 { display: flex; justify-content: space-between; align-items: center; padding: 10px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .ix71-29 { color: var(--text-accent); font-size: 10px; font-weight: 800; }\n  .ix71-30 { color: var(--text-accent); font-size: 16px; display: flex; align-items: center; gap: 10px; margin: 0 0 18px 0; }\n  .ix71-31 { display: flex; align-items: center; gap: 12px; padding: 9px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .ix71-32 { width: 34px; height: 34px; border-radius: 50%; background: rgba(245,158,11,0.12); color: var(--text-accent); display: flex; align-items: center; justify-content: center; font-size: 13px; flex-shrink: 0; }\n  .ix71-33 { flex: 1; color: var(--text-main); font-size: 12.5px; font-weight: 600; }\n  .ix71-34 { color: var(--text-muted); font-size: 11px; white-space: nowrap; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im72-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 20px; }\n  .im72-2 { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; }\n  .im72-3 { min-width: 0; }\n  .im72-4 { display: flex; flex-direction: column; gap: 15px; }\n  .im72-5 { display: flex; flex-direction: column; gap: 12px; }\n  .im72-6 { display: flex; gap: 10px; margin-bottom: 20px; flex-wrap: wrap; }\n  .im72-7 { display: flex; gap: 10px; }\n  .im72-8 { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; }\n  .im72-9 { flex: 1; min-width: 0; }\n  .im72-10 { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }\n  .im72-11 { display: flex; justify-content: space-between; align-items: center; margin-bottom: 18px; }\n.sec-tab {\n  background: transparent;\n  color: var(--text-muted);\n}\n.sec-tab.active {\n  background: var(--grad-gold);\n  color: #000;\n  box-shadow: 0 5px 15px rgba(245, 158, 11, 0.2);\n}\n</style>\n\n";
}
out += "\n\n";
out += &inc(root, &l, lang, stamp, "profile-modal-assets", json!({}));
out += "\n<script src=\"/js/profile-security.js\"></script>\n\n";
out += &inc(root, &l, lang, stamp, "navbar", json!({}));
out += "\n";
out
        }
        "tournaments" => {

let tournaments = get(&l, "tournaments").as_array().cloned().unwrap_or_default();
let en = get(&l, "lang").as_str() != Some("bn");
let mut out = String::new();
out += &inc(root, &l, lang, stamp, "head", json!({}));
out += "\n<style nonce=\"";
out += &(esc(get(&l, "cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz99-1 { padding: 0; margin-bottom: 1.5rem; }\n  .dz99-2 { text-align: center; padding: 3rem; color: var(--text-muted); }\n  .dz99-3 { padding: 15px; border-bottom: 1px solid var(--border-glass); display: flex; justify-content: space-between; align-items: center; }\n  .dz99-4 { font-size: 1rem; font-weight: 700; color: var(--text-main); }\n  .dz99-5 { padding: 15px; }\n  .dz99-6 { padding: 5px 12px; border-radius: 8px; font-size: 13px; color: var(--text-accent); border-color: rgba(245,158,11,0.2); }\n  .dz99-7 { padding: 5px 12px; border-radius: 8px; font-size: 13px; color: var(--text-accent); border-color: rgba(139,92,246,0.2); }\n  .dz99-8 { font-size: .85rem; color: var(--text-muted); margin-bottom: 15px; }\n  .dz99-9 { font-size: .8rem; color: var(--text-muted); display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-bottom: 15px; }\n  .dz99-10 { width: 100%; border-radius: 12px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im100-1 { font-size: 1.8rem; }\n  .im100-2 { display: flex; flex-direction: column; gap: 15px; }\n  .im100-3 { font-size: 3rem; margin-bottom: 1rem; opacity: 0.3; }\n  .im100-4 { display: flex; flex-wrap: wrap; gap: 10px; margin-bottom: 15px; }\n  .im100-5 { grid-column: 1/-1; }\n</style>\n\n";
out += &inc(root, &l, lang, stamp, "navbar", json!({}));
out += "\n<div class=\"container page\">\n  <div class=\"section-header dz99-1\">\n    <h1 class=\"section-title im100-1\"><i class=\"fas fa-trophy\"></i> ";
out += &(te("menu_tournament"));
out += "</h1>\n    <button type=\"button\" class=\"btn btn-primary\" data-rm2=\"tournaments\"";
out += if truthy(get(&l, "user")) { "" } else { " data-login=\"1\"" };
out += ">";
out += &(te("rm_tn_title"));
out += "</button>\n  </div>\n\n  ";
out += &inc(root, &l, lang, stamp, "partials-tournament-showcase", json!({}));
out += "\n\n  <div class=\"im100-2\">\n    ";
if tournaments.is_empty() {
out += "\n      <div class=\"card glass dz99-2\">\n        <i class=\"fas fa-ghost im100-3\"></i>\n        <div>";
out += &(te("no_tournaments"));
out += "</div>\n      </div>\n    ";
} else {
out += "\n      ";
for tour in &tournaments {
out += "\n        <div class=\"card glass\">\n          <div class=\"dz99-3\">\n            <h3 class=\"dz99-4\">";
out += &(esc(get(tour, "name")));
out += "</h3>\n            <span class=\"status-badge status-";
out += &(esc(get(tour, "status")));
out += "\">";
out += &(esc(&json!(if get(tour, "status").as_str() == Some("open") { t("running") } else { text(get(tour, "status")) })));
out += "</span>\n          </div>\n          <div class=\"card-body dz99-5\">\n            <div class=\"im100-4\">\n              <div class=\"glass dz99-6\">\n                <i class=\"fas fa-coins\"></i> ";
out += &(te("prize"));
out += ": ";
out += &(esc(get(tour, "prize_pool")));
out += "\n              </div>\n              <div class=\"glass dz99-7\">\n                <i class=\"fas fa-futbol\"></i> ";
out += &(esc(&json!(or(get(tour, "sport"), "").to_uppercase())));
out += "\n              </div>\n            </div>\n            <p class=\"dz99-8\">\n              ";
out += &(esc(get(tour, "description")));
out += "\n            </p>\n            <div class=\"dz99-9\">\n              <div><i class=\"fas fa-users\"></i> ";
out += &(esc(get(tour, "participant_count")));
out += " / ";
out += &(esc(get(tour, "max_participants")));
out += " ";
out += &(te("participants"));
out += "</div>\n              <div><i class=\"fas fa-ticket-alt\"></i> ";
out += &(te("entry_fee_label"));
out += ": ";
out += &(esc(&json!(if js_num(tour.get("entry_fee")) > 0.0 { text(get(tour, "entry_fee")) } else { t("free") })));
out += "</div>\n              <div class=\"im100-5\"><i class=\"fas fa-calendar-alt\"></i> ";
out += &(te("start"));
out += ": ";
out += &(esc(&json!(locale_day(tour.get("start_date"), en))));
out += "</div>\n            </div>\n            <a href=\"/tournaments/";
out += &(esc(get(tour, "id")));
out += "\" class=\"btn btn-primary dz99-10\">";
out += &(te("details"));
out += "</a>\n          </div>\n        </div>\n      ";
}
out += "\n    ";
}
out += "\n  </div>\n</div>\n";
out += &inc(root, &l, lang, stamp, "reward-modal-assets", json!({}));
out += "\n";
out += "\n";
out += &inc(root, &l, lang, stamp, "partials-floating-promo", json!({}));
out += "\n</body></html>\n";
out
        }
        _ => String::new(),
    }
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

fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

fn us_date(v: Option<&Value>, second: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {d}, {y}, {h12}:{min:02}{} {}", MON[(m - 1) as usize],
        if second { format!(":{sec:02}") } else { String::new() }, if h < 12 { "AM" } else { "PM" })
}

fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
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

fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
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

fn js_str(obj: &Value, k: &str) -> String {
    match obj.get(k) { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(v) => text(v) }
}

fn locale_day(v: Option<&Value>, en: bool) -> String {
    let s = locale_date(v, en);
    s.split(", ").next().unwrap_or(&s).to_string()
}

fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}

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

fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}


#[cfg(test)]
mod tests {
    use super::*;

    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night3_user() {
        let out = r("extra-promotion", json!({"cspNonce": "n"}));
        assert!(out.contains("promotion_center") && out.contains("/payment/deposit")
            && out.contains("nonce=\"n\""), "{out}");
        let out = r("profile-modals-referral", json!({
            "stats": {"totalEarnings": 1500, "totalReferrals": 3, "successfulReferrals": 2,
                "pendingReferrals": 1, "nextStep": {"state": "up", "needDeposit": 500, "bonus": 100},
                "program": {"mode": "slab", "slabs": [{"min": 0, "max": 1000, "amount": 50},
                    {"min": 1001, "max": null, "amount": 100}],
                    "minDeposit": 200, "turnover": {"sports": 3, "casino": 5}},
                "team": [{"username": "m<x>", "created_at": "2026-01-02T00:00:00.000Z",
                    "signup_bonus_paid": true}],
                "history": [{"reason": "signup", "from_username": "f<x>",
                    "created_at": "2026-01-02T00:00:00.000Z", "amount": 50}]},
            "funnel": {"clicks": 10, "signups": 3, "deposits": 2},
            "share": {"link": "https://x/?a=<b>", "whatsapp": "https://wa", "telegram": "https://tg",
                "facebook": "https://fb", "messenger": "https://ms"}}));
        assert!(out.contains("১,৫০০") && out.contains("m&lt;x&gt;") && out.contains("f&lt;x&gt;")
            && out.contains("data-pm-copy=\"https://x/?a=&lt;b&gt;\""), "{out}");
        let out = r("profile-security", json!({"cspNonce": "n", "csrfToken": "c", "isDetail": true,
            "activeTab": "security",
            "user": {"username": "u<x>", "email": "e@x", "full_name": "F", "phone": "01"},
            "pinStatus": {"configured": true, "updatedAt": "2026-01-02T15:04:05.000Z",
                "locked": true, "remainingMs": 90000},
            "emailStatus": {"hasEmail": true, "verified": false}, "bankCards": [],
            "activeSessions": [{"id": 1, "device_type": "Mobile", "device_name": "Ph<x>",
                "ip": "1.2.3.4", "is_current": true, "last_activity": "2026-01-02T15:04:05.000Z"}],
            "recentLogins": [{"browser": "Ch<x>", "os": "Android", "ip": "1.2.3.4",
                "created_at": "2026-01-02T15:04:05.000Z"}],
            "recentActivity": [{"kind": "deposit", "amount": 500,
                "created_at": "2026-01-02T15:04:05.000Z"}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("pin_configured")
            && out.contains("Jan 2, 2026, 3:04 PM") && out.contains("(2 sec_min_left)")
            && out.contains("Ph&lt;x&gt;") && out.contains("Ch&lt;x&gt;"), "{out}");
        let out = r("profile-security", json!({"cspNonce": "n", "safetyScore": 60,
            "safetyLevel": "medium", "personalInfoComplete": true, "hasCryptoWallet": false,
            "hasEwallet": true, "passwordChangedAt": "x", "pinStatus": {"configured": false},
            "lastLogin": {"ip": "9.9.9.9", "created_at": "2026-01-02T15:04:05.000Z"}}));
        assert!(out.contains("60<span>%</span>") && out.contains("sec_safety_medium")
            && out.contains("sc-warning-banner")
            && out.contains("href=\"/profile/security/personal\" class=\"sc-check-row\""), "{out}");
        let out = r("tournaments", json!({"cspNonce": "n", "lang": "bn", "user": {"id": 1},
            "tournaments": [{"id": 3, "name": "Cup<x>", "status": "open", "prize_pool": 1000,
                "sport": "football", "description": "d", "participant_count": 2,
                "max_participants": 10, "entry_fee": 0, "start_date": "2026-01-02T00:00:00.000Z"}]}));
        assert!(out.contains("Cup&lt;x&gt;") && out.contains("FOOTBALL")
            && out.contains("/tournaments/3") && out.contains("২/১/২০২৬"), "{out}");
        for p in ["extra/promotion", "profile/modals/referral", "profile/security", "tournaments"] {
            assert!(super::super::super::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}

}

pub(crate) mod night4 {
//! night-batch-4 পেজ — native Rust rendering (partials.rs থেকে সরানো; helper duplicate, যাতে partials-এ শুধু registration থাকে)।
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
#[allow(unused_mut, unused_variables)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                     t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "games-lobby" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n\n";
            out += "\n\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  .lobby-wrap { padding: 14px 12px 90px; }\n  .lobby-title { font-size: 1.5rem; font-weight: 800; margin-bottom: 12px; }\n  .lobby-controls { display: flex; flex-direction: column; gap: 10px; margin-bottom: 14px; }\n  .lobby-search { width: 100%; padding: 10px 14px; border-radius: 12px;\n    border: 1px solid var(--border-glass); background: var(--bg-card);\n    color: var(--text-main); font-size: 14px; outline: none; }\n  .lobby-tabs { display: flex; gap: 8px; overflow-x: auto; padding-bottom: 4px; }\n  .lobby-tab { flex: 0 0 auto; padding: 7px 14px; border-radius: 999px; font-size: 13px;\n    border: 1px solid var(--border-glass); background: var(--bg-card);\n    color: var(--text-muted); cursor: pointer; white-space: nowrap; }\n  .lobby-tab.active { background: var(--gold); color: #000; font-weight: 700; border-color: var(--gold); }\n  .game-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); gap: 10px; }\n  .game-card { display: block; border-radius: 12px; overflow: hidden;\n    background: var(--bg-card); border: 1px solid var(--border-glass); text-decoration: none; }\n  .game-card img { width: 100%; aspect-ratio: 1/1; object-fit: cover; display: block; }\n  .game-thumb-fallback { width: 100%; aspect-ratio: 1/1; display: flex; align-items: center;\n    justify-content: center; font-size: 26px; background: rgba(255,255,255,.04); }\n  /* ফলব্যাক আর্টের ওপর গেমের নাম */\n  .art-box { position: relative; }\n  .art-name { display: none; position: absolute; left: 0; right: 0; top: 0; padding: 6px; text-align: center; font-size: 11px; font-weight: 800; line-height: 1.25; color: #fff; text-shadow: 0 1px 3px #000; overflow: hidden; max-height: 2.5em; }\n  .art-box.noimg .art-name { display: block; }\n  .game-meta { padding: 7px 8px; }\n  .game-name { font-size: 12px; font-weight: 700; color: var(--text-main);\n    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .game-provider { font-size: 10px; color: var(--text-muted); }\n  .game-suspended { opacity: .55; cursor: not-allowed; filter: grayscale(.7); }\n  .lobby-empty { grid-column: 1/-1; text-align: center; padding: 48px 16px;\n    color: var(--text-muted); font-size: 13px; }\n  .lobby-more { display: block; width: 100%; margin-top: 16px; padding: 11px;\n    border-radius: 12px; border: 1px solid var(--border-glass);\n    background: var(--bg-card); color: var(--text-main); font-size: 13px; cursor: pointer; }\n</style>\n\n<div class=\"lobby-wrap\">\n  <div class=\"lobby-title\">";
            out += &esc(&json!(t("menu_casino")));
            out += "</div>\n\n  <div class=\"lobby-controls\">\n    <input id=\"lobbySearch\" class=\"lobby-search\" type=\"search\"\n           placeholder=\"";
            out += &esc(&({ let a = json!(t("search")); if truthy(&a) { a } else { json!("Search") } }));
            out += "\" value=\"";
            out += &esc(&jget(get(&l, "selected").clone(), "q"));
            out += "\">\n\n    ";
            out += "\n    <div class=\"lobby-tabs\" id=\"categoryTabs\">\n      <button type=\"button\" class=\"lobby-tab ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "selected").clone(), "category")), Some(&json!("all"))))) { json!("active") } else { json!("") }));
            out += "\"\n              data-filter=\"category\" data-value=\"all\">";
            out += &esc(&json!(t("all")));
            out += "</button>\n      ";
            for c in jarr(get(&l, "categories").clone()) { let c = &c;
            out += "\n        <button type=\"button\" class=\"lobby-tab ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "selected").clone(), "category")), Some(&(*c).clone())))) { json!("active") } else { json!("") }));
            out += "\"\n                data-filter=\"category\" data-value=\"";
            out += &esc(&(*c).clone());
            out += "\">";
            out += &esc(&(*c).clone());
            out += "</button>\n      ";
            }
            out += "\n    </div>\n\n    ";
            out += "\n  </div>\n\n  <div class=\"game-grid\" id=\"gameGrid\">\n    ";
            if truthy(&json!(!truthy(&json!(jlen(&get(&l, "games").clone()) as i64)))) {
            out += "\n      <div class=\"lobby-empty\">";
            out += &esc(&json!(t("no_games_found")));
            out += "</div>\n    ";
            }
            out += "\n    ";
            for g in jarr(get(&l, "games").clone()) { let g = &g;
            out += "\n      ";
            if truthy(&jget((*g).clone(), "suspended")) {
            out += "\n      <div class=\"game-card game-suspended\" aria-disabled=\"true\" title=\"";
            out += &esc(&json!(t("auto_suspend_badge")));
            out += "\">\n        <div class=\"art-box";
            out += &esc(&(if truthy(&jget((*g).clone(), "thumbnail_url")) { json!("") } else { json!(" noimg") }));
            out += "\"><img src=\"";
            out += &esc(&({ let a = jget((*g).clone(), "thumbnail_url"); if truthy(&a) { a } else { jget((*g).clone(), "fallback_art") } }));
            out += "\" data-fallback=\"";
            out += &esc(&jget((*g).clone(), "fallback_art"));
            out += "\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" decoding=\"async\"><span class=\"art-name\" aria-hidden=\"true\">";
            out += &esc(&jget((*g).clone(), "name"));
            out += "</span></div>\n        <div class=\"game-meta\">\n          <div class=\"game-name\">";
            out += &esc(&jget((*g).clone(), "name"));
            out += "</div>\n          <div class=\"game-provider\"><strong>";
            out += &esc(&json!(t("auto_suspend_badge")));
            out += "</strong></div>\n        </div>\n      </div>\n      ";
            } else {
            out += "\n      <a class=\"game-card\" href=\"/games/launch/";
            out += &esc(&json!(encode_uri(&text(&jget((*g).clone(), "provider")))));
            out += "/";
            out += &esc(&json!(encode_uri(&text(&jget((*g).clone(), "provider_game_id")))));
            out += "\">\n        <div class=\"art-box";
            out += &esc(&(if truthy(&jget((*g).clone(), "thumbnail_url")) { json!("") } else { json!(" noimg") }));
            out += "\"><img src=\"";
            out += &esc(&({ let a = jget((*g).clone(), "thumbnail_url"); if truthy(&a) { a } else { jget((*g).clone(), "fallback_art") } }));
            out += "\" data-fallback=\"";
            out += &esc(&jget((*g).clone(), "fallback_art"));
            out += "\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" decoding=\"async\"><span class=\"art-name\" aria-hidden=\"true\">";
            out += &esc(&jget((*g).clone(), "name"));
            out += "</span></div>\n        <div class=\"game-meta\">\n          <div class=\"game-name\">";
            out += &esc(&jget((*g).clone(), "name"));
            out += "</div>\n        </div>\n      </a>\n      ";
            }
            out += "\n    ";
            }
            out += "\n  </div>\n\n  ";
            if truthy(&get(&l, "hasMore").clone()) {
            out += "\n    <button type=\"button\" class=\"lobby-more\" id=\"lobbyMore\">";
            out += &esc(&({ let a = json!(t("load_more")); if truthy(&a) { a } else { json!("Load more") } }));
            out += "</button>\n  ";
            }
            out += "\n</div>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n";
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "partials-floating-promo", json!({}))));
            out += "\n\n<script type=\"application/json\" id=\"lobbyConfig\">";
            out += &text(&json!(json_safe(json!({"page": get(&l, "page").clone(), "hasMore": get(&l, "hasMore").clone(), "selected": get(&l, "selected").clone(), "noGamesFound": json!(t("no_games_found")), "suspendedLabel": json!(t("auto_suspend_badge"))}))));
            out += "</script>\n<script src=\"/js/game-img-fallback.js\"></script>\n<script src=\"/js/views/games-lobby.js\"></script>\n</body>\n</html>\n";
            out
        }
        "matches" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz82-1 { padding-top: 14px; }\n  .dz82-2 { display: flex; align-items: center; justify-content: space-between; background: var(--grad-primary); border-radius: 14px; padding: 14px 16px; margin-bottom: 14px; text-decoration: none; }\n  .dz82-3 { color: var(--text-white); font-size: 15px; font-weight: bold; }\n  .dz82-4 { color: rgba(255,255,255,0.85); font-size: 12px; margin-top: 2px; }\n  .dz82-5 { color: var(--text-white); font-size: 22px; }\n  .dz82-6 { display: flex; gap: 8px; overflow-x: auto; padding-bottom: 12px; margin-bottom: 8px; }\n  .dz82-7 { min-width: 75px; text-decoration: none; padding: 10px 6px; flex-shrink: 0; }\n  .dz82-8 { min-width: 90px; text-decoration: none; padding: 10px 6px; flex-shrink: 0; }\n  .dz82-9 { min-width: 85px; text-decoration: none; padding: 10px 6px; flex-shrink: 0; }\n  .dz82-10 { display: flex; align-items: center; gap: 8px; margin-bottom: 14px; font-size: 11px; color: var(--text-muted); }\n  .dz82-11 { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: #10b981; }\n  .dz82-12 { display: none; }\n  .dz82-13 { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: var(--red); animation: livedot 1.5s infinite; }\n  .dz82-14 { margin-left: auto; background: var(--red); color: var(--text-white); padding: 2px 8px; border-radius: 6px; font-size: 11px; }\n  .dz82-15 { margin-top: 18px; }\n  .dz82-16 { margin-left: auto; background: var(--grad-gold); color: #000; padding: 2px 8px; border-radius: 6px; font-size: 11px; }\n  .dz82-17 { display: none; text-align: center; padding: 40px 20px; }\n  .dz82-18 { font-size: 48px; margin-bottom: 12px; }\n  .dz82-19 { font-size: 16px; font-weight: 600; color: var(--text-main); }\n  .dz82-20 { font-size: 13px; color: var(--text-muted); margin-top: 6px; }\n  @keyframes livedot {\n    0%, 100% { opacity: 1; transform: scale(1); }\n    50% { opacity: 0.4; transform: scale(1.5); }\n  }\n  .match-card {\n    background: var(--bg-card);\n    border: 1px solid var(--border-glass);\n    border-radius: 14px;\n    padding: 14px;\n    margin-bottom: 12px;\n    transition: 0.2s;\n  }\n  .match-card.live { border-left: 3px solid #ef4444; }\n  .match-card:hover { border-color: var(--gold); }\n  .jersey {\n    width: 36px; height: 36px;\n    border-radius: 50%;\n    display: flex;\n    align-items: center;\n    justify-content: center;\n    font-size: 18px;\n    flex-shrink: 0;\n  }\n  .jersey-a { background: linear-gradient(135deg,#0ea5e9,#0284c7); }\n  .jersey-b { background: linear-gradient(135deg,#f97316,#ea580c); }\n  .live-badge {\n    display: inline-flex; align-items: center; gap: 5px;\n    background: rgba(239,68,68,0.15);\n    color: var(--red-text);\n    padding: 3px 10px;\n    border-radius: 12px;\n    font-size: 11px;\n    font-weight: 700;\n  }\n  .upcoming-badge {\n    background: rgba(245,158,11,0.15);\n    color: var(--text-accent);\n    padding: 3px 10px;\n    border-radius: 12px;\n    font-size: 11px;\n    font-weight: 700;\n    display: inline-block;\n  }\n  .predict-btn-card {\n    background: var(--grad-gold);\n    color: #000;\n    border: none;\n    border-radius: 10px;\n    padding: 10px;\n    width: 100%;\n    margin-top: 12px;\n    font-weight: 700;\n    font-size: 13px;\n    cursor: pointer;\n    text-decoration: none;\n    text-align: center;\n    display: block;\n  }\n  .skeleton {\n    background: linear-gradient(90deg, rgba(255,255,255,0.05) 25%, rgba(255,255,255,0.1) 50%, rgba(255,255,255,0.05) 75%);\n    background-size: 200% 100%;\n    animation: skel 1.5s infinite;\n    border-radius: 8px;\n    height: 100px;\n    margin-bottom: 12px;\n  }\n  @keyframes skel {\n    0% { background-position: 200% 0; }\n    100% { background-position: -200% 0; }\n  }\n  .cnt { display: inline-block; min-width: 16px; padding: 0 5px; border-radius: 9px; background: var(--red); color: #fff; font-size: 10px; font-weight: 800; }\n  .cnt:empty { display: none; }\n  .flt-row { display: flex; gap: 8px; margin-bottom: 14px; overflow-x: auto; }\n  .flt { flex-shrink: 0; padding: 7px 14px; border-radius: 999px; border: 1px solid var(--border-glass); background: var(--bg-card); color: var(--text-muted); font-weight: 700; font-size: 12px; cursor: pointer; }\n  .flt.active { background: var(--grad-gold); color: #000; border-color: transparent; }\n  .flt-select { appearance: none; padding-right: 14px; max-width: 220px; }\n  .lg-badge { display: inline-block; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding: 2px 8px; border-radius: 6px; background: rgba(148,163,184,.15); color: var(--text-muted); font-size: 10px; font-weight: 700; letter-spacing: .4px; text-transform: uppercase; }\n  .team-logo { width: 36px; height: 36px; border-radius: 50%; object-fit: contain; background: rgba(255,255,255,.06); flex-shrink: 0; }\n  .mc-overs { font-size: 12px; color: var(--text-muted); margin-top: 6px; text-align: center; }\n</style>\n\n<div class=\"container dz82-1\">\n  <!-- Accumulator Banner -->\n  <a class=\"dz82-2\" href=\"/accumulator\">\n    <div>\n      <div class=\"dz82-3\">🎯 ";
            out += &esc(&json!(t("accumulator_bet")));
            out += "</div>\n      <div class=\"dz82-4\">";
            out += &esc(&json!(t("accumulator_desc")));
            out += "</div>\n    </div>\n    <span class=\"dz82-5\">›</span>\n  </a>\n\n  <!-- Sport Tabs (counts = live matches, filled by matches.js) -->\n  <div class=\"dz82-6\">\n    <a href=\"/matches\" class=\"cat-item ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&get(&l, "sport").clone()), Some(&json!("all"))))) { json!("active") } else { json!("") }));
            out += " dz82-7\" data-sport=\"all\">\n      <div>&#127942;</div>";
            out += &esc(&json!(t("all")));
            out += " <span class=\"cnt\" data-cnt=\"all\"></span>\n    </a>\n    <a href=\"/matches/cricket\" class=\"cat-item ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&get(&l, "currentPage").clone()), Some(&json!("cricket"))))) { json!("active") } else { json!("") }));
            out += " dz82-9\" data-sport=\"cricket\">\n      <div>&#127951;</div>";
            out += &esc(&json!(t("sport_cricket")));
            out += " <span class=\"cnt\" data-cnt=\"cricket\"></span>\n    </a>\n    <a href=\"/matches/football\" class=\"cat-item ";
            out += &esc(&(if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "currentPage").clone()), Some(&json!("football")))); if truthy(&a) { json!(strict_eq(Some(&get(&l, "sport").clone()), Some(&json!("football")))) } else { a } })) { json!("active") } else { json!("") }));
            out += " dz82-9\" data-sport=\"football\">\n      <div>&#9917;</div>";
            out += &esc(&json!(t("sport_football")));
            out += " <span class=\"cnt\" data-cnt=\"football\"></span>\n    </a>\n    <a href=\"/matches/tennis\" class=\"cat-item ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&get(&l, "currentPage").clone()), Some(&json!("tennis"))))) { json!("active") } else { json!("") }));
            out += " dz82-9\" data-sport=\"tennis\">\n      <div>&#127934;</div>";
            out += &esc(&json!(t("sport_tennis")));
            out += " <span class=\"cnt\" data-cnt=\"tennis\"></span>\n    </a>\n    <a href=\"/matches/worldcup\" class=\"cat-item ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&get(&l, "currentPage").clone()), Some(&json!("worldcup"))))) { json!("active") } else { json!("") }));
            out += " dz82-8\">\n      <div>&#127775;</div>";
            out += &esc(&json!(t("world_cup")));
            out += "\n    </a>\n  </div>\n\n  <!-- Status filters -->\n  <div class=\"flt-row\" id=\"statusFilters\">\n    <button type=\"button\" class=\"flt active\" data-filter=\"all\">";
            out += &esc(&json!(t("filter_all")));
            out += "</button>\n    <button type=\"button\" class=\"flt\" data-filter=\"live\">";
            out += &esc(&json!(t("filter_inplay")));
            out += "</button>\n    <button type=\"button\" class=\"flt\" data-filter=\"today\">";
            out += &esc(&json!(t("stat_today")));
            out += "</button>\n    <button type=\"button\" class=\"flt\" data-filter=\"tomorrow\">";
            out += &esc(&json!(t("filter_tomorrow")));
            out += "</button>\n    <select class=\"flt flt-select\" id=\"leagueFilter\" aria-label=\"";
            out += &esc(&json!(t("filter_competitions")));
            out += "\">\n      <option value=\"\">";
            out += &esc(&json!(t("filter_competitions")));
            out += "</option>\n    </select>\n  </div>\n\n  <!-- Live connection status -->\n  <div class=\"dz82-10\">\n    <span class=\"dz82-11\" id=\"liveDot\"></span>\n    <span id=\"liveStatus\">";
            out += &esc(&json!(t("connection_status")));
            out += "</span>\n  </div>\n\n  <!-- Live section -->\n  <div class=\"dz82-12\" id=\"liveSection\">\n    <div class=\"section-title\">\n      <span class=\"dz82-13\"></span>\n      ";
            out += &esc(&json!(t("live_now")));
            out += "\n      <span id=\"liveCount\" class=\"badge dz82-14\">0</span>\n    </div>\n    <div id=\"liveList\"></div>\n  </div>\n\n  <!-- Upcoming section -->\n  <div class=\"dz82-15\" id=\"upcomingSection\">\n    <div class=\"section-title\">\n      📅 ";
            out += &esc(&json!(t("upcoming_matches")));
            out += "\n      <span id=\"upcomingCount\" class=\"badge dz82-16\">0</span>\n    </div>\n    <div id=\"upcomingList\">\n      <div class=\"skeleton\"></div>\n      <div class=\"skeleton\"></div>\n      <div class=\"skeleton\"></div>\n    </div>\n  </div>\n\n  <!-- Empty state -->\n  <div id=\"emptyState\" class=\"card dz82-17\">\n    <div class=\"dz82-18\">⚽🏏</div>\n    <div class=\"dz82-19\">";
            out += &esc(&json!(t("no_matches_found")));
            out += "</div>\n    <div class=\"dz82-20\">";
            out += &esc(&json!(t("check_back_later")));
            out += "</div>\n  </div>\n\n</div>\n\n<script src=\"/socket.io/socket.io.js\"></script>\n  <script src=\"/js/socket-client.js\"></script>\n<script type=\"application/json\" id=\"matchesConfig\">";
            out += &text(&json!(json_safe(json!({"sport": get(&l, "sport").clone(), "loggedIn": json!(!truthy(&json!(!truthy(&get(&l, "user").clone())))), "matchLabel": json!(t("match")), "teamA": json!(t("team_a")), "teamB": json!(t("team_b")), "locale": (if truthy(&json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("bn"))))) { json!("bn-BD") } else { json!("en-US") }), "liveLabel": json!(t("live_label")), "upcoming": json!(t("upcoming_matches")), "predictNow": json!(t("predict_now")), "loginToPredict": json!(t("login_to_predict")), "lastUpdate": ({ let a = json!(t("last_update_label")); if truthy(&a) { a } else { json!("Last Update") } }), "statusOk": json!(t("live_status_ok")), "statusError": json!(t("live_status_error"))}))));
            out += "</script>\n<script src=\"/js/views/matches.js\"></script>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "partials-footer", json!({}))));
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n";
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "partials-floating-promo", json!({}))));
            out += "\n\n</body>\n</html>\n";
            out
        }
        "notifications" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  body .container.dz85-1 { padding: calc(18px + env(safe-area-inset-top, 0px)) 16px 110px !important; max-width: 800px; margin: 0 auto; }\n  .dz85-2 { font-size: 0.75rem; color: var(--text-muted); }\n  .dz85-3 { width: 8px; height: 8px; background: var(--gold); border-radius: 50%; }\n  .dz85-4 { color: var(--text-main); font-weight: 600; margin-bottom: 2px; }\n  .dz85-5 { color: var(--text-muted); font-size: 0.9rem; }\n  .dz85-6 { padding: 3rem; text-align: center; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im86-1 { font-size: 1.8rem; font-weight: 800; margin-bottom: 1.5rem; }\n  .im86-2 { display: flex; flex-direction: column; gap: 12px; }\n  .im86-3 { font-size: 1.5rem; margin-top: 4px; }\n  .im86-4 { flex: 1; }\n  .im86-5 { display: flex; justify-content: space-between; align-items: center; margin-bottom: 4px; }\n  .im86-6 { font-size: 3rem; margin-bottom: 1rem; }\n</style>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n\n<div class=\"container dz85-1\">\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  <h1 class=\"im86-1\">✉️ ";
            out += &esc(&json!(t("sm_messages")));
            out += "</h1>\n\n  <div class=\"layout-grid im86-2\">\n    ";
            if truthy(&({ let a = get(&l, "notifications").clone(); if truthy(&a) { json!(jcmp(&json!(jlen(&get(&l, "notifications").clone()) as i64), &json!(0), ">")) } else { a } })) {
            out += "\n      ";
            for n in jarr(get(&l, "notifications").clone()) { let n = &n;
            out += "\n        ";
            out += "\n        <div class=\"glass-card pm-rowlink\" role=\"button\" tabindex=\"0\" data-pm-row=\"";
            out += &esc(&json!(js_json(&json!({"title": json!(string_of(Some(&({ let a = jget((*n).clone(), "title"); if truthy(&a) { a } else { json!("") } })))), "tone": (if truthy(&json!(strict_eq(Some(&jget((*n).clone(), "type")), Some(&json!("success"))))) { json!("won") } else { (if truthy(&json!(strict_eq(Some(&jget((*n).clone(), "type")), Some(&json!("warning"))))) { json!("lost") } else { json!("") }) }), "rows": Value::Array(vec![Value::Array(vec![json!(t("type")), json!(string_of(Some(&({ let a = jget((*n).clone(), "type"); if truthy(&a) { a } else { json!("-") } }))))]), Value::Array(vec![json!(t("description")), json!(string_of(Some(&({ let a = jget((*n).clone(), "message"); if truthy(&a) { a } else { json!("-") } }))))]), Value::Array(vec![json!(t("date")), json!(locale_date(Some(&jget((*n).clone(), "created_at")), en))])])}))));
            out += "\" style=\"padding:1rem;display:flex;gap:15px;align-items:start;opacity:";
            out += &esc(&(if truthy(&jget((*n).clone(), "is_read")) { json!("0.7") } else { json!("1") }));
            out += ";border-left:4px solid ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget((*n).clone(), "type")), Some(&json!("success"))))) { json!("#10b981") } else { (if truthy(&json!(strict_eq(Some(&jget((*n).clone(), "type")), Some(&json!("warning"))))) { json!("#f59e0b") } else { json!("var(--secondary)") }) }));
            out += "\">\n          <div class=\"im86-3\">\n            ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget((*n).clone(), "type")), Some(&json!("success"))))) { json!("✅") } else { (if truthy(&json!(strict_eq(Some(&jget((*n).clone(), "type")), Some(&json!("warning"))))) { json!("⚠️") } else { json!("ℹ️") }) }));
            out += "\n          </div>\n          <div class=\"im86-4\">\n            <div class=\"im86-5\">\n              <div class=\"dz85-2\">\n                ";
            out += &esc(&json!(locale_date(Some(&jget((*n).clone(), "created_at")), en)));
            out += "\n              </div>\n              ";
            if truthy(&json!(!truthy(&jget((*n).clone(), "is_read")))) {
            out += "\n                <span class=\"dz85-3\"></span>\n              ";
            }
            out += "\n            </div>\n            <div class=\"dz85-4\">";
            out += &esc(&jget((*n).clone(), "title"));
            out += "</div>\n            <div class=\"dz85-5\">";
            out += &esc(&jget((*n).clone(), "message"));
            out += "</div>\n          </div>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"glass-card dz85-6\">\n        <div class=\"im86-6\">✉️</div>\n        <p>";
            out += &esc(&json!(t("sm_no_messages")));
            out += "</p>\n      </div>\n    ";
            }
            out += "\n  </div>\n</div>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "profile-modal-assets", json!({}))));
            out += "\n";
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "partials-floating-promo", json!({}))));
            out += "\n</body>\n</html>\n";
            out
        }
        "profile-badges" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut earnedCount = Value::Null;
            let mut total = Value::Null;
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<link rel=\"stylesheet\" href=\"/css/reward-pages-b.css?v=";
            out += &esc(&({ let a = get(&l, "assetVersion").clone(); if truthy(&a) { a } else { json!("dev") } }));
            out += "\">\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz73-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz73-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz73-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz73-4 { background: var(--grad-primary); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz73-5 { color: var(--text-white); font-size: 22px; font-weight: 900; }\n  .dz73-6 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz73-7 { color: var(--text-main); font-size: 13px; font-weight: bold; }\n  .dz73-8 { color: var(--text-muted); font-size: 11px; margin-top: 3px; line-height: 1.4; }\n  .dz73-9 { color: #10b981; font-size: 11px; font-weight: bold; }\n  .dz73-10 { color: var(--text-muted); font-size: 11px; }\n  .dz73-11 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im74-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im74-2 { font-size: 40px; margin-bottom: 6px; }\n  .im74-3 { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }\n  .im74-4 { margin-top: 8px; }\n  .rwd-claim-form { margin: 0; }\n  .rwd-claim-btn { background: var(--grad-primary); color: var(--text-white); border: 0; border-radius: 999px; padding: 6px 16px; font-size: 12px; font-weight: 700; cursor: pointer; }\n</style>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n<div class=\"container dz73-1\">\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("loadError").is_none() { "undefined" } else { jtypeof(get(&l, "loadError")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "loadError").clone() } else { a } })) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &esc(&json!(t("common_stats_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im74-1\">\n    <a class=\"dz73-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz73-3\">🏆 ";
            out += &esc(&json!(t("bdg_title")));
            out += "</h1>\n  </div>\n\n  ";
            earnedCount = json!(jlen(&Value::Array(jarr(({ let a = get(&l, "badges").clone(); if truthy(&a) { a } else { Value::Array(vec![]) } })).into_iter().filter(|b| truthy(&{ jget((*b).clone(), "earned") })).collect())) as i64);
            total = json!(jlen(&({ let a = get(&l, "badges").clone(); if truthy(&a) { a } else { Value::Array(vec![]) } })) as i64);
            out += "\n\n  <!-- সারাংশ -->\n  <div class=\"dz73-4\">\n    <div class=\"im74-2\">🏆</div>\n    <div class=\"dz73-5\">";
            out += &esc(&earnedCount.clone());
            out += " / ";
            out += &esc(&total.clone());
            out += "</div>\n    <div class=\"dz73-6\">";
            out += &esc(&json!(t("bdg_earned")));
            out += "</div>\n  </div>\n\n  <!-- ব্যাজ গ্রিড -->\n  <div class=\"im74-3\">\n    ";
            for b in jarr(({ let a = get(&l, "badges").clone(); if truthy(&a) { a } else { Value::Array(vec![]) } })) { let b = &b;
            out += "\n      <div style=\"background:";
            out += &esc(&(if truthy(&jget((*b).clone(), "earned")) { json!("rgba(16,185,129,0.1)") } else { json!("rgba(255,255,255,0.04)") }));
            out += ";border:1px solid ";
            out += &esc(&(if truthy(&jget((*b).clone(), "earned")) { json!("#10b981") } else { json!("rgba(255,255,255,0.08)") }));
            out += ";border-radius:14px;padding:16px;text-align:center;";
            out += &esc(&(if truthy(&jget((*b).clone(), "earned")) { json!("") } else { json!("opacity:0.55;") }));
            out += "\">\n        <div style=\"font-size:38px;margin-bottom:6px;";
            out += &esc(&(if truthy(&jget((*b).clone(), "earned")) { json!("") } else { json!("filter:grayscale(1);") }));
            out += "\">";
            out += &esc(&jget((*b).clone(), "icon"));
            out += "</div>\n        <div class=\"dz73-7\">";
            out += &esc(&(if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("en")))); if truthy(&a) { jget((*b).clone(), "code") } else { a } })) { json!(t(&text(&jadd(json!("bdg_n_"), jget((*b).clone(), "code"))))) } else { jget((*b).clone(), "name") }));
            out += "</div>\n        <div class=\"dz73-8\">";
            out += &esc(&(if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("en")))); if truthy(&a) { jget((*b).clone(), "code") } else { a } })) { json!(t(&text(&jadd(json!("bdg_d_"), jget((*b).clone(), "code"))))) } else { jget((*b).clone(), "desc") }));
            out += "</div>\n        <div class=\"im74-4\">\n          ";
            if truthy(&({ let a = jget((*b).clone(), "earned"); if truthy(&a) { jget((*b).clone(), "claimable") } else { a } })) {
            out += "\n            <form method=\"POST\" action=\"/profile/badges/";
            out += &esc(&json!(encode_uri(&text(&jget((*b).clone(), "code")))));
            out += "/claim\" class=\"rwd-claim-form\">\n              <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &esc(&({ let a = get(&l, "csrfToken").clone(); if truthy(&a) { a } else { json!("") } }));
            out += "\">\n              <button type=\"submit\" class=\"rwd-claim-btn\">";
            out += &esc(&json!(t("claim")));
            out += " +";
            out += &esc(&jget((*b).clone(), "reward"));
            out += "</button>\n            </form>\n          ";
            } else if truthy(&jget((*b).clone(), "earned")) {
            out += "\n            <span class=\"dz73-9\">✅ ";
            out += &esc(&json!(t("badge_earned")));
            out += " (+";
            out += &esc(&jget((*b).clone(), "reward"));
            out += ")</span>\n          ";
            } else {
            out += "\n            <span class=\"dz73-10\">🔒 +";
            out += &esc(&jget((*b).clone(), "reward"));
            out += " ";
            out += &esc(&json!(t("taka")));
            out += "</span>\n          ";
            }
            out += "\n        </div>\n      </div>\n    ";
            }
            out += "\n  </div>\n\n  <p class=\"dz73-11\">\n    ";
            out += &esc(&json!(t("bdg_info_1")));
            out += "<br>\n    ";
            out += &esc(&json!(t("bdg_info_2")));
            out += "\n  </p>\n\n</div>\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n</body></html>\n";
            out
        }
        "profile-cards" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut LOGO_MAP = Value::Null;
            let mut closeBtn = Value::Null;
            let mut fabBtn = Value::Null;
            let mut img = Value::Null;
            let mut k = Value::Null;
            let mut kE = Value::Null;
            let mut kindCrypto = Value::Null;
            let mut kindEwallet = Value::Null;
            let mut modal = Value::Null;
            let mut nm = Value::Null;
            let mut overlay = Value::Null;
            let mut sel = Value::Null;
            let mut typeField = Value::Null;
            let mut v = Value::Null;
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n\n  body { background-color: var(--bg-dark) !important; color: var(--text-main) !important; font-family: 'Hind Siliguri', sans-serif; }\n  .cd-wrap { max-width: 480px; margin: 0 auto; padding-bottom: 110px; }\n  .cd-topbar { background: #000; color: #fff; padding: 14px 16px; display: flex; align-items: center; gap: 14px; position: sticky; top: 0; z-index: 50; }\n  .cd-topbar a { color: #fff; text-decoration: none; }\n  .cd-topbar h1 { font-size: 16px; font-weight: 700; margin: 0; }\n\n  .cd-section { padding: 18px 16px 0; }\n  .cd-count { font-size: 13px; font-weight: 600; margin-bottom: 14px; }\n  .cd-count b { color: #e61e26; }\n\n  .cd-item { background: var(--bg-surface); border: 1px solid var(--border-glass); border-radius: 18px; padding: 16px; display: flex; align-items: center; gap: 14px; margin-bottom: 12px; position: relative; overflow: hidden; }\n  .cd-item .ic { width: 48px; height: 48px; border-radius: 14px; background: rgba(230,30,38,0.12); color: #e61e26; display: flex; align-items: center; justify-content: center; font-size: 20px; }\n  .cd-item h3 { font-size: 16px; margin: 0 0 2px; }\n  .cd-item p { color: var(--text-muted); font-family: monospace; font-size: 13px; margin: 0; letter-spacing: 1px; }\n  .cd-item .del { color: #e61e26; background: none; border: none; font-size: 18px; margin-left: auto; }\n\n  .cd-empty { text-align: center; padding: 40px 20px; color: var(--text-muted); }\n  .cd-empty .icon-circle { width: 110px; height: 110px; border-radius: 50%; background: var(--bg-surface); display: flex; align-items: center; justify-content: center; margin: 0 auto 20px; }\n  .cd-empty h3 { color: var(--text-main); font-size: 18px; margin-bottom: 6px; }\n  .cd-load-error { text-align: center; padding: 40px; color: #f87171; }\n  .cd-load-error-icon { font-size: 48px; margin-bottom: 12px; }\n\n  .fab-container { position: fixed; bottom: 100px; left: 0; right: 0; display: flex; justify-content: center; z-index: 50; pointer-events: none; }\n  .fab-btn { width: 58px; height: 58px; border-radius: 50%; background: #e61e26; color: #fff; display: flex; align-items: center; justify-content: center; font-size: 22px; border: none; box-shadow: 0 8px 22px rgba(230,30,38,0.4); pointer-events: auto; }\n\n  .overlay { opacity: 0; visibility: hidden; transition: all 0.3s ease; position: fixed; inset: 0; background: rgba(0,0,0,0.5); z-index: 1000; }\n  .overlay.active { opacity: 1; visibility: visible; }\n  /* z-index ১০১ ছিল, কিন্তু .pub-bottom-nav-এর z-index ৯০০ — নেভ শিটের ওপরে বসে Save বাটন ঢেকে দিত।\n     এখন overlay ও শিট দুটোই নেভের ওপরে; শিটের উচ্চতা সীমিত + ভেতরে স্ক্রল, তাই ছোট স্ক্রিনেও বাটন পৌঁছানো যায়। */\n  .bottom-sheet { transform: translateY(100%); transition: transform 0.35s cubic-bezier(0.4,0,0.2,1); position: fixed; bottom: 0; left: 0; right: 0; max-width: 480px; margin: 0 auto; background: var(--bg-surface); border-radius: 28px 28px 0 0; z-index: 1001; border-top: 1px solid var(--border-glass); max-height: 92vh; max-height: 92dvh; overflow-y: auto; -webkit-overflow-scrolling: touch; overscroll-behavior: contain; }\n  .bottom-sheet.active { transform: translateY(0); }\n  .sheet-inner { padding: 26px 26px 12px; }\n  .sheet-handle { width: 44px; height: 5px; background: var(--border-glass); border-radius: 10px; margin: 0 auto 20px; }\n  .sheet-head { display: flex; justify-content: space-between; align-items: center; margin-bottom: 20px; }\n  .sheet-head h2 { font-size: 20px; margin: 0; }\n  .sheet-head p { color: var(--text-muted); font-size: 11px; text-transform: uppercase; letter-spacing: 1px; margin: 2px 0 0; }\n  .sheet-head button { width: 38px; height: 38px; border-radius: 50%; border: none; background: var(--bg-dark); color: var(--text-muted); }\n\n  .kind-toggle { display: flex; gap: 8px; margin-bottom: 18px; }\n  .kind-btn { flex: 1; text-align: center; padding: 10px; border-radius: 12px; border: 2px solid var(--border-glass); font-weight: 700; cursor: pointer; color: var(--text-muted); }\n  .kind-btn.active { border-color: #e61e26; color: #e61e26; }\n\n  .sheet-field { margin-bottom: 16px; }\n  .sheet-field label { display: block; font-size: 12px; font-weight: 700; margin-bottom: 6px; text-transform: uppercase; letter-spacing: 1px; color: var(--text-muted); }\n  .sheet-field select, .sheet-field input { width: 100%; padding: 14px; border-radius: 16px; border: 2px solid var(--border-glass); background: var(--bg-dark); color: var(--text-main); font-weight: 700; }\n  .sheet-field select:focus, .sheet-field input:focus { outline: none; border-color: #e61e26; }\n  /* Save বাটন শিটের নিচে sticky — স্ক্রল করলেও সবসময় দেখা যায়; নিচে safe-area জায়গা */\n  .sheet-actions { position: sticky; bottom: 0; z-index: 2; margin: 0 -26px; padding: 12px 26px calc(16px + env(safe-area-inset-bottom, 0px)); background: var(--bg-surface); border-top: 1px solid var(--border-glass); }\n  .sheet-submit { width: 100%; padding: 15px; border: none; border-radius: 16px; background: #e61e26; color: #fff; font-weight: 800; font-size: 16px; }\n\n  /* ওয়ালেট তালিকার আইটেমে লোগো (পেজে যেমন আছে তেমন আইকনের জায়গায়) */\n  .cd-item .ic.has-logo { background: transparent; padding: 0; overflow: hidden; }\n  .cd-item .ic.has-logo img { width: 100%; height: 100%; object-fit: cover; border-radius: inherit; display: block; }\n\n  /* Add-new শিটে নির্বাচিত ওয়ালেটের লোগো প্রিভিউ */\n  .wallet-logo-preview { display: none; align-items: center; gap: 10px; margin-top: 10px; }\n  .wallet-logo-preview.show { display: flex; }\n  .wallet-logo-preview img { width: 40px; height: 40px; border-radius: 10px; object-fit: cover; }\n  .wallet-logo-preview span { font-weight: 700; font-size: 14px; }\n</style>\n<link rel=\"stylesheet\" href=\"/css/modal-unify.css?v=";
            out += &esc(&({ let a = get(&l, "assetVersion").clone(); if truthy(&a) { a } else { json!("dev") } }));
            out += "\">\n\n";
            out += "\n<div class=\"cd-wrap\">\n  <div class=\"cd-topbar\">\n    ";
            if truthy(&get(&l, "returnToWithdraw").clone()) {
            out += "<a href=\"/payment/withdraw\" data-back><i class=\"fas fa-chevron-left\"></i></a>";
            } else {
            out += "<a href=\"/profile\" data-back><i class=\"fas fa-chevron-left\"></i></a>";
            }
            out += "\n    <h1>";
            out += &esc(&json!(t("cw_title")));
            out += "</h1>\n  </div>\n\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("loadError").is_none() { "undefined" } else { jtypeof(get(&l, "loadError")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "loadError").clone() } else { a } })) {
            out += "\n    ";
            out += "\n    <div class=\"cd-section\">\n      <div id=\"cardsLoadError\" role=\"alert\" class=\"cd-load-error\">\n        <div class=\"cd-load-error-icon\">⚠️</div>\n        <div>";
            out += &esc(&json!(t("common_cards_load_failed")));
            out += "</div>\n      </div>\n    </div>\n  ";
            } else {
            out += "\n  <div class=\"cd-section\">\n    <div class=\"cd-count\">";
            out += &esc(&json!(t("cw_ewallet_count")));
            out += " <b>";
            out += &esc(&(if truthy(&get(&l, "cards").clone()) { json!(jlen(&get(&l, "cards").clone()) as i64) } else { json!(0) }));
            out += "</b></div>\n    ";
            if truthy(&({ let a = get(&l, "cards").clone(); if truthy(&a) { json!(jcmp(&json!(jlen(&get(&l, "cards").clone()) as i64), &json!(0), ">")) } else { a } })) {
            out += "\n      ";
            for c in jarr(get(&l, "cards").clone()) { let c = &c;
            out += "\n        <div class=\"cd-item\">\n          <div class=\"ic";
            if truthy(&json!(wallet_logo(&jget((*c).clone(), "bank_name")))) {
            out += " has-logo";
            }
            out += "\">";
            if truthy(&json!(wallet_logo(&jget((*c).clone(), "bank_name")))) {
            out += "<img src=\"/images/";
            out += &esc(&json!(wallet_logo(&jget((*c).clone(), "bank_name"))));
            out += ".png\" alt=\"";
            out += &esc(&jget((*c).clone(), "bank_name"));
            out += "\">";
            } else {
            out += "<i class=\"fas fa-wallet\"></i>";
            }
            out += "</div>\n          <div><h3>";
            out += &esc(&jget((*c).clone(), "bank_name"));
            out += "</h3><p>";
            out += &esc(&jget((*c).clone(), "account_number"));
            out += "</p></div>\n          <form action=\"/profile/cards/delete/";
            out += &esc(&jget((*c).clone(), "id"));
            out += "\" method=\"POST\" class=\"card-delete-form\" data-confirm=\"";
            out += &esc(&json!(t("cw_are_you_sure")));
            out += "\" data-confirm-danger>\n            <button type=\"submit\" class=\"del\"><i class=\"far fa-times-circle\"></i></button>\n          </form>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"cd-empty\">\n        <div class=\"icon-circle\"><i class=\"fas fa-wallet\" style=\"font-size:36px; opacity:0.25;\"></i></div>\n        <h3>";
            out += &esc(&json!(t("cw_empty_ewallet")));
            out += "</h3>\n      </div>\n    ";
            }
            out += "\n  </div>\n\n  <div class=\"cd-section\">\n    <div class=\"cd-count\">";
            out += &esc(&json!(t("cw_crypto_count")));
            out += " <b>";
            out += &esc(&(if truthy(&get(&l, "cryptoCards").clone()) { json!(jlen(&get(&l, "cryptoCards").clone()) as i64) } else { json!(0) }));
            out += "</b></div>\n    ";
            if truthy(&({ let a = get(&l, "cryptoCards").clone(); if truthy(&a) { json!(jcmp(&json!(jlen(&get(&l, "cryptoCards").clone()) as i64), &json!(0), ">")) } else { a } })) {
            out += "\n      ";
            for c in jarr(get(&l, "cryptoCards").clone()) { let c = &c;
            out += "\n        <div class=\"cd-item\">\n          <div class=\"ic";
            if truthy(&json!(wallet_logo(&jget((*c).clone(), "bank_name")))) {
            out += " has-logo";
            }
            out += "\">";
            if truthy(&json!(wallet_logo(&jget((*c).clone(), "bank_name")))) {
            out += "<img src=\"/images/";
            out += &esc(&json!(wallet_logo(&jget((*c).clone(), "bank_name"))));
            out += ".png\" alt=\"";
            out += &esc(&jget((*c).clone(), "bank_name"));
            out += "\">";
            } else {
            out += "<i class=\"fab fa-bitcoin\"></i>";
            }
            out += "</div>\n          <div><h3>";
            out += &esc(&jget((*c).clone(), "bank_name"));
            out += "</h3><p>";
            out += &esc(&jget((*c).clone(), "account_number"));
            out += "</p></div>\n          <form action=\"/profile/cards/delete/";
            out += &esc(&jget((*c).clone(), "id"));
            out += "\" method=\"POST\" class=\"card-delete-form\" data-confirm=\"";
            out += &esc(&json!(t("cw_are_you_sure")));
            out += "\" data-confirm-danger>\n            <button type=\"submit\" class=\"del\"><i class=\"far fa-times-circle\"></i></button>\n          </form>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"cd-empty\">\n        <div class=\"icon-circle\"><i class=\"fab fa-bitcoin\" style=\"font-size:36px; opacity:0.25;\"></i></div>\n        <h3>";
            out += &esc(&json!(t("cw_empty_wallets")));
            out += "</h3>\n      </div>\n    ";
            }
            out += "\n  </div>\n  ";
            }
            out += "\n</div>\n\n<div class=\"fab-container\">\n  <button id=\"fabAddBtn\" class=\"fab-btn\"><i class=\"fas fa-plus\"></i></button>\n</div>\n\n<div id=\"modalOverlay\" class=\"overlay pu-overlay\"></div>\n<div id=\"bottomSheet\" class=\"bottom-sheet pu-sheet\">\n  <div class=\"sheet-inner\">\n    <div class=\"sheet-handle\"></div>\n    <div class=\"sheet-head\">\n      <div><h2 class=\"pu-title\">";
            out += &esc(&json!(t("cw_add_new")));
            out += "</h2><p>";
            out += &esc(&json!(t("ui_add_new_wallet")));
            out += "</p></div>\n      <button id=\"closeSheetBtn\" class=\"pu-close\"><i class=\"fas fa-times\"></i></button>\n    </div>\n\n    <form action=\"/profile/cards/add\" method=\"POST\">\n      ";
            if truthy(&get(&l, "returnToWithdraw").clone()) {
            out += "<input type=\"hidden\" name=\"from\" value=\"withdraw\">";
            }
            out += "\n      <div class=\"kind-toggle\">\n        <div class=\"kind-btn active\" id=\"kindEwallet\">";
            out += &esc(&json!(t("cw_ewallet")));
            out += "</div>\n        <div class=\"kind-btn\" id=\"kindCrypto\">";
            out += &esc(&json!(t("cw_crypto")));
            out += "</div>\n      </div>\n      <input type=\"hidden\" name=\"wallet_kind\" id=\"walletKindInput\" value=\"ewallet\">\n\n      <div class=\"sheet-field\" id=\"ewalletTypeField\">\n        <label>";
            out += &esc(&json!(t("cw_wallet_type")));
            out += "</label>\n        <select name=\"bank_name\" class=\"pu-input\" required>\n          <option value=\"\" disabled selected>";
            out += &esc(&json!(t("cw_select_ewallet")));
            out += "</option>\n          <option value=\"bKash\">bKash</option>\n          <option value=\"Nagad\">Nagad</option>\n          <option value=\"Rocket\">Rocket</option>\n          <option value=\"Upay\">Upay</option>\n          <option value=\"Bank Account\">";
            out += &esc(&json!(t("ui_bank_account")));
            out += "</option>\n        </select>\n        <div class=\"wallet-logo-preview\" id=\"walletLogoPreview\"><img alt=\"\" id=\"walletLogoImg\"><span id=\"walletLogoName\"></span></div>\n      </div>\n\n      <div class=\"sheet-field\">\n        <label>";
            out += &esc(&json!(t("cw_account_label")));
            out += "</label>\n        <input type=\"text\" name=\"account_number\" class=\"pu-input\" placeholder=\"";
            out += &esc(&json!(t("cw_account_placeholder")));
            out += "\" required>\n      </div>\n\n\n      <div class=\"sheet-actions\">\n        <button type=\"submit\" class=\"sheet-submit pu-btn-gold\">";
            out += &esc(&json!(t("cw_confirm_wallet")));
            out += "</button>\n      </div>\n    </form>\n  </div>\n</div>\n\n<script nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  function toggleModal(show) {\n    var modal = document.getElementById('bottomSheet');\n    var overlay = document.getElementById('modalOverlay');\n    if (!modal || !overlay) return;\n    modal.classList.toggle('active', show);\n    overlay.classList.toggle('active', show);\n    document.body.style.overflow = show ? 'hidden' : '';\n  }\n  function setKind(kind) {\n    document.getElementById('walletKindInput').value = kind;\n    document.getElementById('kindEwallet').classList.toggle('active', kind === 'ewallet');\n    document.getElementById('kindCrypto').classList.toggle('active', kind === 'crypto');\n    var sel = document.querySelector('#ewalletTypeField select');\n    if (kind === 'crypto') {\n      sel.innerHTML = '<option value=\"USDT (TRC20)\">USDT (TRC20)</option><option value=\"USDT (BEP20)\">USDT (BEP20)</option><option value=\"Bitcoin\">Bitcoin</option>';\n    } else {\n      sel.innerHTML = '<option value=\"\" disabled selected>";
            out += &esc(&json!(t("cw_select_ewallet")));
            out += "</option><option value=\"bKash\">bKash</option><option value=\"Nagad\">Nagad</option><option value=\"Rocket\">Rocket</option><option value=\"Upay\">Upay</option><option value=\"Bank Account\">";
            out += &esc(&json!(t("ui_bank_account")));
            out += "</option>';\n    }\n  }\n\n  document.addEventListener('DOMContentLoaded', function(){\n    var fabBtn = document.getElementById('fabAddBtn');\n    if (fabBtn) fabBtn.addEventListener('click', function(){ toggleModal(true); });\n\n    var overlay = document.getElementById('modalOverlay');\n    if (overlay) overlay.addEventListener('click', function(){ toggleModal(false); });\n\n    if (document.querySelector('#bottomSheet input[name=\"from\"]')) toggleModal(true);\n    var closeBtn = document.getElementById('closeSheetBtn');\n    if (closeBtn) closeBtn.addEventListener('click', function(){ toggleModal(false); });\n\n    var kindEwallet = document.getElementById('kindEwallet');\n    if (kindEwallet) kindEwallet.addEventListener('click', function(){ setKind('ewallet'); });\n\n    var kindCrypto = document.getElementById('kindCrypto');\n    if (kindCrypto) kindCrypto.addEventListener('click', function(){ setKind('crypto'); });\n\n    // লোগো প্রিভিউ: select বদলালে (এবং ই-ওয়ালেট/ক্রিপ্টো টগলে options রিসেট হলেও) আপডেট হয়।\n    var LOGO_MAP = { bkash: 'bkash', nagad: 'nagad', rocket: 'rocket', upay: 'upay', usdt: 'usdt', tether: 'usdt' };\n    function updateLogoPreview() {\n      var sel = document.querySelector('#ewalletTypeField select');\n      var box = document.getElementById('walletLogoPreview');\n      var img = document.getElementById('walletLogoImg');\n      var nm = document.getElementById('walletLogoName');\n      if (!sel || !box || !img || !nm) return;\n      var v = (sel.value || '').toLowerCase(), file = '';\n      for (var k in LOGO_MAP) { if (v.indexOf(k) !== -1) { file = LOGO_MAP[k]; break; } }\n      if (!file) { box.classList.remove('show'); return; }\n      img.src = '/images/' + file + '.png';\n      nm.textContent = sel.value;\n      box.classList.add('show');\n    }\n    var typeField = document.getElementById('ewalletTypeField');\n    if (typeField) typeField.addEventListener('change', updateLogoPreview);\n    var kE = document.getElementById('kindEwallet'), kC = document.getElementById('kindCrypto');\n    if (kE) kE.addEventListener('click', updateLogoPreview);\n    if (kC) kC.addEventListener('click', updateLogoPreview);\n    updateLogoPreview();\n\n    // কার্ড মোছার নিশ্চিতকরণ এখন গ্লোবাল data-confirm মডাল (ui-hooks.js) সামলায়\n  });\n</script>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n</body></html>\n";
            out
        }
        "profile-contest" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut medal = Value::Null;
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz59-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz59-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz59-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz59-4 { background: linear-gradient(135deg,#f59e0b,#d97706); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz59-5 { color: var(--text-main); font-size: 16px; font-weight: bold; }\n  .dz59-6 { color: rgba(255,255,255,0.9); font-size: 13px; margin-top: 2px; }\n  .dz59-7 { color: rgba(255,255,255,0.9); font-size: 12px; margin-top: 6px; }\n  .dz59-8 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; margin-bottom: 16px; }\n  .dz59-9 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz59-10 { display: flex; justify-content: space-between; align-items: center; padding: 8px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz59-11 { color: var(--text-main); font-size: 13px; }\n  .dz59-12 { color: #f59e0b; font-size: 13px; font-weight: bold; }\n  .dz59-13 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; }\n  .dz59-14 { color: var(--text-muted); font-size: 14px; font-weight: bold; min-width: 24px; }\n  .dz59-15 { color: #10b981; font-size: 13px; font-weight: bold; }\n  .dz59-16 { color: var(--text-muted); font-size: 13px; text-align: center; padding: 10px; }\n  .dz59-17 { margin-top: 12px; padding-top: 12px; border-top: 1px solid rgba(255,255,255,0.1); text-align: center; color: var(--text-muted); font-size: 12px; }\n  .dz59-18 { color: #f59e0b; }\n  .dz59-19 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  .dz59-20 { display: block; text-align: center; background: var(--gold,#f59e0b); color: #000; text-decoration: none; padding: 12px; border-radius: 10px; font-weight: bold; margin-top: 12px; }\n  .dz59-21 { color: var(--text-main); font-weight: bold; font-size: 15px; margin-bottom: 12px; }\n  .dz59-22 { background: rgba(255,255,255,0.05); border-radius: 14px; padding: 16px; margin-bottom: 12px; }\n  .dz59-23 { color: var(--text-muted); font-size: 12px; margin-bottom: 8px; }\n  .dz59-24 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im60-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im60-2 { font-size: 40px; margin-bottom: 6px; }\n  .im60-3 { display: flex; align-items: center; gap: 10px; }\n  .im60-4 { margin-top: 24px; }\n</style>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n<div class=\"container dz59-1\">\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("loadError").is_none() { "undefined" } else { jtypeof(get(&l, "loadError")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "loadError").clone() } else { a } })) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &esc(&json!(t("common_stats_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im60-1\">\n    <a class=\"dz59-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz59-3\">";
            out += &esc(&json!(t("ct_title")));
            out += "</h1>\n  </div>\n\n  ";
            if truthy(&get(&l, "contest").clone()) {
            out += "\n    <!-- ব্যানার -->\n    <div class=\"dz59-4\">\n      <div class=\"im60-2\">🏆</div>\n      <div class=\"dz59-5\">";
            out += &esc(&json!(t("ct_monthly")));
            out += "</div>\n      <div class=\"dz59-6\">";
            out += &esc(&jget(get(&l, "contest").clone(), "monthName"));
            out += "</div>\n      <div class=\"dz59-7\">";
            out += &esc(&json!(t("ct_tagline")));
            out += "</div>\n    </div>\n\n    <!-- প্রাইজ তালিকা -->\n    <div class=\"dz59-8\">\n      <div class=\"dz59-9\">";
            out += &esc(&json!(t("ct_prizes")));
            out += "</div>\n      ";
            for p in jarr(jget(get(&l, "contest").clone(), "prizes")) { let p = &p;
            medal = (if truthy(&json!(strict_eq(Some(&jget((*p).clone(), "rank")), Some(&json!(1))))) { json!("🥇") } else { (if truthy(&json!(strict_eq(Some(&jget((*p).clone(), "rank")), Some(&json!(2))))) { json!("🥈") } else { (if truthy(&json!(strict_eq(Some(&jget((*p).clone(), "rank")), Some(&json!(3))))) { json!("🥉") } else { json!("🏅") }) }) });
            out += "\n        <div class=\"dz59-10\">\n          <span class=\"dz59-11\">";
            out += &esc(&medal.clone());
            out += " ";
            out += &esc(&jget((*p).clone(), "rank"));
            out += &esc(&json!(t("ct_place_suffix")));
            out += "</span>\n          <span class=\"dz59-12\">";
            out += &esc(&jget((*p).clone(), "prize"));
            out += "</span>\n        </div>\n      ";
            }
            out += "\n    </div>\n\n    <!-- লিডারবোর্ড -->\n    <div class=\"dz59-13\">\n      <div class=\"dz59-9\">";
            out += &esc(&json!(t("ct_leaderboard")));
            out += "</div>\n\n      ";
            if truthy(&json!(jcmp(&json!(jlen(&jget(get(&l, "contest").clone(), "leaders")) as i64), &json!(0), ">"))) {
            out += "\n        ";
            for lv in jarr(jget(get(&l, "contest").clone(), "leaders")) { let lv = &lv;
            medal = (if truthy(&json!(strict_eq(Some(&jget((*lv).clone(), "rank")), Some(&json!(1))))) { json!("🥇") } else { (if truthy(&json!(strict_eq(Some(&jget((*lv).clone(), "rank")), Some(&json!(2))))) { json!("🥈") } else { (if truthy(&json!(strict_eq(Some(&jget((*lv).clone(), "rank")), Some(&json!(3))))) { json!("🥉") } else { jadd(jget((*lv).clone(), "rank"), json!(".")) }) }) });
            out += "\n          <div style=\"display:flex;justify-content:space-between;align-items:center;padding:10px 12px;margin-bottom:6px;border-radius:10px;background:";
            out += &esc(&(if truthy(&jget((*lv).clone(), "isMe")) { json!("rgba(245,158,11,0.15)") } else { json!("rgba(255,255,255,0.03)") }));
            out += ";border:1px solid ";
            out += &esc(&(if truthy(&jget((*lv).clone(), "isMe")) { json!("#f59e0b") } else { json!("transparent") }));
            out += ";\">\n            <div class=\"im60-3\">\n              <span class=\"dz59-14\">";
            out += &esc(&medal.clone());
            out += "</span>\n              <span class=\"dz59-11\">";
            out += &esc(&jget((*lv).clone(), "username"));
            out += &esc(&(if truthy(&jget((*lv).clone(), "isMe")) { json!(t("ct_you_suffix")) } else { json!("") }));
            out += "</span>\n            </div>\n            <span class=\"dz59-15\">";
            out += &esc(&jget((*lv).clone(), "referrals"));
            out += &esc(&json!(t("ct_referrals_suffix")));
            out += "</span>\n          </div>\n        ";
            }
            out += "\n      ";
            } else {
            out += "\n        <div class=\"dz59-16\">";
            out += &esc(&json!(t("ct_nobody_yet")));
            out += "</div>\n      ";
            }
            out += "\n\n      <!-- আমার অবস্থান (টপ ২০-তে না থাকলে) -->\n      ";
            if truthy(&jget(get(&l, "contest").clone(), "myRank")) {
            out += "\n        <div class=\"dz59-17\">\n          ";
            out += &esc(&json!(t("ct_your_referrals")));
            out += " <strong class=\"dz59-18\">";
            out += &esc(&jget(jget(get(&l, "contest").clone(), "myRank"), "referrals"));
            out += "</strong> ";
            out += &esc(&json!(t("ct_refer_more")));
            out += "\n        </div>\n      ";
            }
            out += "\n    </div>\n\n    <p class=\"dz59-19\">\n      ";
            out += &esc(&json!(t("ct_prizes_at_month_end")));
            out += "<br>\n      ";
            out += &esc(&json!(t("ct_share_link")));
            out += "\n    </p>\n\n    <a class=\"dz59-20\" href=\"/profile/referral\">\n      ";
            out += &esc(&json!(t("ct_view_my_link")));
            out += "\n    </a>\n\n    <!-- পাস্ট কনটেস্ট রেজাল্ট -->\n    ";
            if truthy(&({ let a = get(&l, "pastContests").clone(); if truthy(&a) { json!(jcmp(&json!(jlen(&get(&l, "pastContests").clone()) as i64), &json!(0), ">")) } else { a } })) {
            out += "\n      <div class=\"im60-4\">\n        <div class=\"dz59-21\">";
            out += &esc(&json!(t("ct_past_results")));
            out += "</div>\n        ";
            for pc in jarr(get(&l, "pastContests").clone()) { let pc = &pc;
            out += "\n          <div class=\"dz59-22\">\n            <div class=\"dz59-23\">";
            out += &esc(&jget((*pc).clone(), "monthName"));
            out += "</div>\n            ";
            for lv in jarr(jget((*pc).clone(), "leaders")) { let lv = &lv;
            medal = (if truthy(&json!(strict_eq(Some(&jget((*lv).clone(), "rank")), Some(&json!(1))))) { json!("🥇") } else { (if truthy(&json!(strict_eq(Some(&jget((*lv).clone(), "rank")), Some(&json!(2))))) { json!("🥈") } else { (if truthy(&json!(strict_eq(Some(&jget((*lv).clone(), "rank")), Some(&json!(3))))) { json!("🥉") } else { jadd(jget((*lv).clone(), "rank"), json!(".")) }) }) });
            out += "\n              <div style=\"display:flex;justify-content:space-between;padding:6px 0;";
            out += &esc(&(if truthy(&jget((*lv).clone(), "isMe")) { json!("color:#f59e0b;") } else { json!("color:var(--text-muted);") }));
            out += "font-size:13px;\">\n                <span>";
            out += &esc(&medal.clone());
            out += " ";
            out += &esc(&jget((*lv).clone(), "username"));
            out += &esc(&(if truthy(&jget((*lv).clone(), "isMe")) { json!(t("ct_you_suffix")) } else { json!("") }));
            out += "</span>\n                <span>";
            out += &esc(&jget((*lv).clone(), "referrals"));
            out += &esc(&json!(t("ct_referrals_suffix")));
            if truthy(&jget((*lv).clone(), "prize")) {
            out += " — ";
            out += &esc(&jget((*lv).clone(), "prize"));
            }
            out += "</span>\n              </div>\n            ";
            }
            out += "\n          </div>\n        ";
            }
            out += "\n      </div>\n    ";
            }
            out += "\n\n  ";
            } else {
            out += "\n    <div class=\"dz59-24\">\n      ";
            out += &esc(&json!(t("ct_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n</body></html>\n";
            out
        }
        "profile-periodic" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<link rel=\"stylesheet\" href=\"/css/reward-pages-b.css?v=";
            out += &esc(&({ let a = get(&l, "assetVersion").clone(); if truthy(&a) { a } else { json!("dev") } }));
            out += "\">\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz55-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz55-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz55-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz55-4 { background: var(--grad-secondary); border-radius: 16px; padding: 20px; margin-bottom: 16px; }\n  .dz55-5 { color: #fff; font-size: 16px; font-weight: bold; margin-bottom: 4px; }\n  .dz55-6 { color: rgba(255,255,255,0.9); font-size: 12px; margin-bottom: 14px; }\n  .dz55-7 { background: rgba(0,0,0,0.2); border-radius: 10px; padding: 12px; margin-bottom: 12px; }\n  .dz55-8 { display: flex; justify-content: space-between; padding: 4px 0; }\n  .dz55-9 { color: rgba(255,255,255,0.85); font-size: 13px; }\n  .dz55-10 { color: #fff; font-size: 13px; font-weight: bold; }\n  .dz55-11 { color: #fff; font-size: 15px; font-weight: bold; }\n  .dz55-12 { text-align: center; color: #d1fae5; font-size: 13px; font-weight: bold; }\n  .dz55-13 { width: 100%; background: #fff; color: var(--secondary); border: none; border-radius: 10px; padding: 12px; font-weight: bold; font-size: 14px; cursor: pointer; }\n  .dz55-14 { text-align: center; color: rgba(255,255,255,0.85); font-size: 12px; }\n  .dz55-15 { color: rgba(255,255,255,0.85); font-size: 13px; text-align: center; }\n  .dz55-16 { background: var(--grad-primary); border-radius: 16px; padding: 20px; margin-bottom: 16px; }\n  .dz55-17 { text-align: center; color: rgba(255,255,255,0.85); font-size: 13px; font-weight: bold; }\n  .dz55-18 { width: 100%; background: #fff; color: var(--secondary); border: none; border-radius: 10px; padding: 12px; font-weight: bold; font-size: 14px; cursor: pointer; }\n  .dz55-19 { margin-top: 14px; border-top: 1px solid rgba(255,255,255,0.15); padding-top: 12px; }\n  .dz55-20 { display: flex; justify-content: space-between; padding: 5px 0; font-size: 12px; }\n  .dz55-21 { color: rgba(255,255,255,0.8); }\n  .dz55-22 { color: #fde68a; font-weight: bold; }\n  .dz55-23 { font-size: .75rem; color: var(--text-muted); text-align: center; line-height: 1.6; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im56-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im56-2 { margin: 0; }\n</style>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n<div class=\"container dz55-1\">\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("loadError").is_none() { "undefined" } else { jtypeof(get(&l, "loadError")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "loadError").clone() } else { a } })) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &esc(&json!(t("common_stats_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im56-1\">\n    <a class=\"dz55-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz55-3\">📅 ";
            out += &esc(&json!(t("per_title")));
            out += "</h1>\n  </div>\n\n  <!-- সাপ্তাহিক ক্যাশব্যাক -->\n  <div class=\"dz55-4\">\n    <div class=\"dz55-5\">🗓️ ";
            out += &esc(&json!(t("per_weekly_cashback")));
            out += "</div>\n    <div class=\"dz55-6\">";
            out += &esc(&json!(t("per_weekly_desc")));
            out += "</div>\n\n    ";
            if truthy(&get(&l, "weekly").clone()) {
            out += "\n      <div class=\"dz55-7\">\n        <div class=\"dz55-8\">\n          <span class=\"dz55-9\">";
            out += &esc(&json!(t("per_net_loss_7d")));
            out += "</span>\n          <span class=\"dz55-10\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "weekly").clone(), "netLoss")), en)));
            out += "</span>\n        </div>\n        <div class=\"dz55-8\">\n          <span class=\"dz55-9\">";
            out += &esc(&json!(t("per_cashback_10")));
            out += "</span>\n          <span class=\"dz55-11\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "weekly").clone(), "amount")), en)));
            out += " ";
            out += &esc(&json!(t("taka")));
            out += "</span>\n        </div>\n      </div>\n      ";
            if truthy(&jget(get(&l, "weekly").clone(), "claimed")) {
            out += "\n        <div class=\"dz55-12\">✅ ";
            out += &esc(&json!(t("per_weekly_claimed")));
            out += "</div>\n      ";
            } else if truthy(&jget(get(&l, "weekly").clone(), "available")) {
            out += "\n        <form class=\"im56-2\" action=\"/profile/periodic/weekly\" method=\"POST\">\n          <button class=\"dz55-13\" type=\"submit\">\n            🗓️ ";
            out += &esc(&json!(t("per_weekly_claim")));
            out += "\n          </button>\n        </form>\n      ";
            } else {
            out += "\n        <div class=\"dz55-14\">";
            out += &esc(&json!(js_replace(&text(&json!(t("periodic_not_enough_loss"))), "{item}", &text(&json!(t("cb_title"))))));
            out += "</div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"dz55-15\">";
            out += &esc(&json!(t("per_load_error")));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n\n  <!-- মাসিক রিওয়ার্ড -->\n  <div class=\"dz55-16\">\n    <div class=\"dz55-5\">📆 ";
            out += &esc(&json!(t("per_monthly_reward")));
            out += "</div>\n    <div class=\"dz55-6\">";
            out += &esc(&json!(t("per_monthly_desc")));
            out += "</div>\n\n    ";
            if truthy(&get(&l, "monthly").clone()) {
            out += "\n      <div class=\"dz55-7\">\n        <div class=\"dz55-8\">\n          <span class=\"dz55-9\">";
            out += &esc(&json!(t("per_monthly_total_bet")));
            out += "</span>\n          <span class=\"dz55-10\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "monthly").clone(), "turnover")), en)));
            out += "</span>\n        </div>\n        <div class=\"dz55-8\">\n          <span class=\"dz55-9\">";
            out += &esc(&json!(t("per_bonus_due")));
            out += "</span>\n          <span class=\"dz55-11\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "monthly").clone(), "bonus")), en)));
            out += " ";
            out += &esc(&json!(t("taka")));
            out += "</span>\n        </div>\n      </div>\n\n      ";
            if truthy(&jget(get(&l, "monthly").clone(), "claimed")) {
            out += "\n        <div class=\"dz55-17\">✅ ";
            out += &esc(&json!(t("per_monthly_claimed")));
            out += "</div>\n      ";
            } else if truthy(&jget(get(&l, "monthly").clone(), "available")) {
            out += "\n        <form class=\"im56-2\" action=\"/profile/periodic/monthly\" method=\"POST\">\n          <button class=\"dz55-18\" type=\"submit\">\n            📆 ";
            out += &esc(&json!(t("per_monthly_claim")));
            out += "\n          </button>\n        </form>\n      ";
            } else {
            out += "\n        <div class=\"dz55-14\">";
            out += &esc(&json!(t("per_monthly_none")));
            out += "</div>\n      ";
            }
            out += "\n\n      <!-- টিয়ার তালিকা -->\n      <div class=\"dz55-19\">\n        ";
            out += "\n        ";
            for tier in jarr(jget(get(&l, "monthly").clone(), "tiers")) { let tier = &tier;
            out += "\n          <div class=\"dz55-20\">\n            <span class=\"dz55-21\">";
            out += &esc(&json!(js_replace(&text(&json!(t("per_tier_bet"))), "{value}", &text(&json!(locale_num(Some(&jget((*tier).clone(), "min")), en))))));
            out += "</span>\n            <span class=\"dz55-22\">";
            out += &esc(&json!(js_replace(&text(&json!(t("per_coins"))), "{value}", &text(&jget((*tier).clone(), "bonus")))));
            out += "</span>\n          </div>\n        ";
            }
            out += "\n      </div>\n    ";
            } else {
            out += "\n      <div class=\"dz55-15\">";
            out += &esc(&json!(t("per_load_error")));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n\n  <p class=\"dz55-23\">\n    ";
            out += &esc(&json!(t("per_footer")));
            out += "\n  </p>\n\n</div>\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n</body></html>\n";
            out
        }
        "profile-rewards" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut achTitle = Value::Null;
            let mut hasBadgePreview = Value::Null;
            let mut n = Value::Null;
            let mut nextText = Value::Null;
            let mut pct = Value::Null;
            let mut rb = Value::Null;
            let mut reached = Value::Null;
            let mut rwCats = Value::Null;
            let mut rwVip = Value::Null;
            let mut target = Value::Null;
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz75-1 { max-width: 600px; margin: 0 auto; padding: 15px; }\n  .dz75-2 { font-size: 1.4rem; font-weight: 800; margin-bottom: 1rem; text-align: center; color: var(--text-accent); }\n  .dz75-3 { color: var(--text-accent); font-size: 11.5px; font-weight: 700; text-decoration: none; }\n  .dz75-4 { padding: .9rem; }\n  .dz75-5 { display: flex; gap: 10px; overflow-x: auto; padding-bottom: 4px; -webkit-overflow-scrolling: touch; }\n  .dz75-6 { flex: 0 0 auto; background: rgba(245,158,11,0.08); border: 1px solid rgba(245,158,11,0.2); border-radius: 14px; padding: 12px 14px; display: flex; flex-direction: column; align-items: center; gap: 6px; min-width: 72px; }\n  .dz75-7 { font-size: 10px; color: var(--text-main); font-weight: 700; text-align: center; line-height: 1.3; }\n  .dz75-8 { text-align: center; color: var(--muted); font-size: 12.5px; padding: 14px 0; }\n  .dz75-9 { background: linear-gradient(135deg,#008F5A,#006A4E); border: none; }\n  .dz75-10 { padding: 1rem 1.1rem; display: flex; align-items: center; gap: 14px; }\n  .dz75-11 { color: #fff; font-weight: 800; font-size: 14px; }\n  .dz75-12 { color: rgba(255,255,255,0.85); font-size: 11.5px; margin-top: 2px; }\n  .dz75-13 { color: #fff; font-size: 13px; font-weight: 700; background: rgba(255,255,255,0.2); padding: 6px 12px; border-radius: 16px; white-space: nowrap; }\n  .dz75-14 { text-align: center; padding: 1.2rem; }\n  .dz75-15 { font-size: .8rem; color: var(--muted); }\n  .dz75-16 { font-size: 2rem; font-weight: 900; color: var(--text-accent); margin: .3rem 0; }\n  .dz75-17 { position: relative; background: rgba(255,255,255,0.1); border-radius: 20px; height: 16px; overflow: hidden; margin: .6rem 0; }\n  .dz75-18 { width: 0%; height: 100%; background: var(--grad-gold,linear-gradient(90deg,#f59e0b,#fbbf24)); transition: width 1s ease-out; }\n  .dz75-19 { font-size: .78rem; font-weight: 800; color: var(--text-accent); }\n  .dz75-20 { font-size: .78rem; color: var(--muted); margin-top: 2px; }\n  .dz75-21 { margin-bottom: 1rem; border: 1px solid var(--gold); }\n  .dz75-22 { font-size: .85rem; color: var(--text-main); }\n  .dz75-23 { font-size: 1.8rem; font-weight: 900; color: #10b981; margin: .3rem 0; }\n  .dz75-24 { width: 100%; background: rgba(255,255,255,0.1); color: var(--muted); cursor: not-allowed; }\n  .dz75-25 { font-size: .9rem; color: var(--muted); }\n  .dz75-26 { text-decoration: none; display: flex; align-items: center; gap: 12px; background: linear-gradient(135deg,#C92034,#CE465C); border-radius: 16px; padding: 12px 14px; }\n  .dz75-27 { color: rgba(255,255,255,0.85); font-size: 11.5px; margin-top: 1px; }\n  .dz75-28 { background: linear-gradient(135deg,#C51B26,#C5532C); border-radius: 16px; padding: 12px 14px; }\n  .dz75-29 { color: #ff2331; font-size: 13px; font-weight: 700; background: #fff; border: none; padding: 6px 12px; border-radius: 16px; white-space: nowrap; cursor: pointer; }\n  .dz75-30 { display: none; grid-template-columns: repeat(3,minmax(0,1fr)); gap: 8px; margin-top: 12px; }\n  .dz75-30 .egg-cell { display:flex; align-items:center; justify-content:center; min-width:0; min-height:72px; aspect-ratio:1/1; padding:6px; border:1px solid rgba(255,255,255,.28); border-radius:12px; background:rgba(255,255,255,.14); cursor:pointer; }\n  .dz75-30 .egg-cell img { display:block; width:100%; max-width:76px; height:auto; object-fit:contain; pointer-events:none; }\n  .dz75-30 .egg-cell:focus-visible { outline:2px solid var(--gold,#f5c542); outline-offset:2px; }\n  @media(max-width:360px){ .dz75-30 { gap:5px; } .dz75-30 .egg-cell { min-height:64px; } }\n  .dz75-31 { display: none; color: #fff; font-weight: 700; font-size: 13px; text-align: center; margin-top: 10px; }\n  .dz75-32 { display: flex; align-items: center; gap: 12px; background: linear-gradient(135deg,#C51B26,#D62828); border-radius: 16px; padding: 12px 14px; }\n  .dz75-33 { color: #D62828; font-size: 13px; font-weight: 700; background: #fff; border: none; padding: 6px 12px; border-radius: 16px; white-space: nowrap; cursor: pointer; }\n  .dz75-34 { font-size: .72rem; color: var(--muted); text-align: center; margin-top: 10px; }\n  .dz75-35 { padding: 0; }\n  .dz75-36 { width: 100%; border-collapse: collapse; }\n  .dz75-37 { border-bottom: 1px solid var(--border-glass); }\n  .dz75-38 { padding: .7rem; text-align: left; font-size: .8rem; color: var(--muted); }\n  .dz75-39 { padding: .7rem; text-align: right; font-size: .8rem; color: var(--muted); }\n  .dz75-40 { padding: .7rem; text-align: right; font-weight: 700; color: var(--text-accent); }\n  .dz75-41 { font-size: .75rem; color: var(--muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  .dz75-42 { text-align: center; padding: 2rem; color: var(--muted); }\n  .dz75-43 { text-decoration: none; display: flex; align-items: center; gap: 12px; background: rgba(255,255,255,0.05); border: 1px solid var(--border-glass); border-radius: 16px; padding: 12px 14px; }\n  .dz75-44 { color: var(--text-main); font-weight: 800; font-size: 14px; }\n  .dz75-45 { color: var(--muted); font-size: 11.5px; margin-top: 1px; }\n  .dz75-46 { color: var(--text-accent); font-size: 12px; font-weight: 700; background: rgba(245,158,11,0.12); padding: 6px 12px; border-radius: 16px; white-space: nowrap; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im76-1 { margin-bottom: 1rem; }\n  .im76-2 { display: flex; align-items: center; justify-content: space-between; }\n  .im76-3 { font-size: 22px; }\n  .im76-4 { text-decoration: none; display: block; margin-bottom: 1rem; }\n  .im76-5 { font-size: 26px; }\n  .im76-6 { flex: 1; min-width: 0; }\n  .im76-7 { width: 100%; justify-content: center; font-weight: 700; }\n  .im76-8 { display: flex; flex-direction: column; gap: 12px; }\n  .im76-9 { display: flex; align-items: center; gap: 12px; }\n  /* ক্লেইম বাকি আইটেমের হাইলাইট: লাল ডট + স্পন্দিত \"ক্লেইম করুন\"; ক্লেইম হলে/না থাকলে ধূসর (শুধু দেখানো) */\n  .rw-hl { position: relative; }\n  .rw-dot { position: absolute; top: -5px; right: -5px; width: 14px; height: 14px; border-radius: 50%; background: #e53935; border: 2px solid #fff; box-shadow: 0 0 8px rgba(229,57,53,.8); animation: rwPulse 1.2s infinite; z-index: 2; }\n  .rw-claim { background: #e53935 !important; color: #fff !important; animation: rwPulse 1.2s infinite; }\n  .rw-gray { filter: grayscale(1); opacity: .55; }\n  .rw-locked-txt { white-space: normal !important; max-width: 150px; font-size: 11px !important; line-height: 1.25; text-align: center; }\n  @keyframes rwPulse { 0% { transform: scale(1); box-shadow: 0 0 0 0 rgba(229,57,53,.7); } 70% { transform: scale(1.06); box-shadow: 0 0 0 8px rgba(229,57,53,0); } 100% { transform: scale(1); box-shadow: 0 0 0 0 rgba(229,57,53,0); } }\n  @media (prefers-reduced-motion: reduce) { .rw-dot, .rw-claim { animation: none; } }\n\n  /* Part 4: reward cards, status badges and claim controls — page-scoped */\n  .dz75-1{width:100%;max-width:600px;padding:clamp(12px,3.5vw,18px)}\n  .dz75-21{border-radius:16px;overflow:hidden}\n  .dz75-28,.dz75-32{position:relative;display:flex;align-items:center;gap:12px;min-width:0;border-radius:16px;padding:14px;box-shadow:0 5px 14px rgba(0,0,0,.14)}\n  .dz75-28{display:block}\n  .im76-9{display:flex;align-items:center;gap:12px;min-width:0}\n  .im76-9 .im76-5{flex:0 0 auto}\n  .im76-6{flex:1 1 auto;min-width:0}\n  .dz75-27,.dz75-45{line-height:1.45;overflow-wrap:anywhere}\n  .dz75-29,.dz75-33{flex:0 0 auto;min-height:40px;padding:8px 13px;border-radius:999px;font-size:12px;line-height:1.2;white-space:normal}\n  .dz75-29:focus-visible,.dz75-33:focus-visible,.dz75-24:focus-visible{outline:3px solid var(--text-accent,#ffe28a);outline-offset:2px}\n  .dz75-30{width:100%;max-width:360px;margin:14px auto 0;gap:8px}\n  .dz75-30 .egg-cell{min-width:0;min-height:0;width:100%;aspect-ratio:1/1}\n  .dz75-31{padding:9px 10px;border-radius:10px;background:rgba(0,0,0,.18);line-height:1.5}\n  .dz75-43{min-width:0;gap:10px;padding:13px;border-radius:14px}\n  .dz75-46{flex:0 0 auto;max-width:42%;white-space:normal;text-align:center;line-height:1.25}\n  .rw-dot{top:5px;right:5px}\n  .rw-claim{border-radius:999px}\n  .rw-locked-txt{max-width:132px}\n  @media(max-width:420px){\n    .dz75-1{padding:12px}\n    .dz75-28,.dz75-32{gap:9px;padding:12px}\n    .im76-9{gap:9px}\n    .im76-5{font-size:23px}\n    .dz75-11,.dz75-44{font-size:13px}\n    .dz75-27,.dz75-45{font-size:11px}\n    .dz75-29,.dz75-33{max-width:118px;padding:8px 10px;font-size:11px}\n    .dz75-30{gap:6px;max-width:320px}\n    .dz75-30 .egg-cell{padding:4px}\n    .dz75-30 .egg-cell img{max-width:68px}\n    .dz75-43{gap:8px;padding:11px}\n    .dz75-46{font-size:10px;padding:5px 8px}\n  }\n  @media(max-width:340px){\n    .dz75-28,.dz75-32{flex-wrap:wrap}\n    .dz75-28 .im76-9{width:100%}\n    .dz75-29,.dz75-33{width:100%;max-width:none}\n    .dz75-30{gap:4px}\n  }\n  @media(prefers-reduced-motion:reduce){.dz75-18,.rw-dot,.rw-claim{transition:none;animation:none}}\n\n</style>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n<div class=\"container page dz75-1 rw-page\">\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("loadError").is_none() { "undefined" } else { jtypeof(get(&l, "loadError")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "loadError").clone() } else { a } })) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &esc(&json!(t("common_stats_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <h1 class=\"dz75-2\" data-rw-title>\n    ";
            out += &esc(&json!(t("pf2_my_rewards")));
            out += "\n  </h1>\n  <noscript><style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">.rw-cat[hidden]{display:block!important}</style></noscript>\n\n  ";
            rb = (if truthy(&({ let a = ({ let a = json!(!strict_eq(Some(&json!(if l.get("rewardBadges").is_none() { "undefined" } else { jtypeof(get(&l, "rewardBadges")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "rewardBadges").clone() } else { a } }); if truthy(&a) { jget(get(&l, "rewardBadges").clone(), "items") } else { a } })) { jget(get(&l, "rewardBadges").clone(), "items") } else { json!({}) });
            out += "\n  ";
            if truthy(&get(&l, "reward").clone()) {
            out += "\n    ";
            rwCats = Value::Array(vec![json!({"k": json!("claim"), "img": json!("claim"), "n": Value::Array(vec![json!("luckyWheel"), json!("goldenEgg"), json!("redPacket"), json!("freeBet"), json!("missions")])}), json!({"k": json!("cash"), "img": json!("cash"), "n": Value::Array(vec![json!("cashback"), json!("periodic")])}), json!({"k": json!("turn"), "img": json!("turn"), "n": Value::Array(vec![json!("sportsTurnover"), json!("loyalty")])}), json!({"k": json!("more"), "img": json!("more"), "n": Value::Array(vec![json!("badges"), json!("streak")])})]);
            rwVip = (if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("vip").is_none() { "undefined" } else { jtypeof(get(&l, "vip")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "vip").clone() } else { a } })) { get(&l, "vip").clone() } else { Value::Null });
            out += "\n    <div class=\"rw-home\" data-rw-home>\n      <div class=\"rw-id\">\n        <div class=\"rw-id-top\">\n          <span class=\"rw-id-av\"";
            if truthy(&jget(get(&l, "user").clone(), "avatar")) {
            out += " data-sm-avatar=\"";
            out += &esc(&jget(get(&l, "user").clone(), "avatar"));
            out += "\"";
            }
            out += ">";
            out += &esc(&(if truthy(&jget(get(&l, "user").clone(), "avatar")) { json!("") } else { json!(text(&json!(nb4_char_at(&text(&json!(string_of(Some(&({ let a = jget(get(&l, "user").clone(), "username"); if truthy(&a) { a } else { json!("") } }))))), 0))).to_uppercase()) }));
            out += "</span>\n          <div class=\"rw-id-main\">\n            <div class=\"rw-id-name\"><span>";
            out += &esc(&jget(get(&l, "user").clone(), "username"));
            out += "</span><button type=\"button\" class=\"rw-id-btn\" data-rw-copy=\"";
            out += &esc(&jget(get(&l, "user").clone(), "username"));
            out += "\" aria-label=\"";
            out += &esc(&json!(t("copy")));
            out += "\"><i class=\"fas fa-copy\" aria-hidden=\"true\"></i></button></div>\n            <div class=\"rw-id-bal\">৳ <span class=\"js-balance\">";
            out += &esc(&json!(locale_num(Some(&({ let a = jget(get(&l, "user").clone(), "coins"); if truthy(&a) { a } else { json!(0) } })), en)));
            out += "</span><button type=\"button\" class=\"rw-id-btn\" data-navbar-action=\"refresh-balance\" aria-label=\"";
            out += &esc(&json!(t("refresh")));
            out += "\"><i class=\"fas fa-rotate-right\" aria-hidden=\"true\"></i></button></div>\n          </div>\n        </div>\n        ";
            if truthy(&rwVip.clone()) {
            out += "\n        <a class=\"rw-id-vip\" href=\"/profile/vip\">\n          <span class=\"rw-id-row\"><b><i class=\"fas fa-crown\" aria-hidden=\"true\"></i> VIP";
            out += &esc(&json!(locale_num(Some(&({ let a = jget(rwVip.clone(), "level"); if truthy(&a) { a } else { json!(0) } })), en)));
            out += "</b><span>";
            out += &esc(&json!(t("rwc_perks")));
            out += " <i class=\"fas fa-circle-chevron-right\" aria-hidden=\"true\"></i><span class=\"rw-n\" data-reward-sum=\"vipCard\"";
            if truthy(&json!(!truthy(&jget(rb.clone(), "vipCard")))) {
            out += " hidden";
            }
            out += ">";
            out += &esc(&({ let a = jget(rb.clone(), "vipCard"); if truthy(&a) { a } else { json!(0) } }));
            out += "</span></span></span>\n          <span class=\"rw-id-row\"><span class=\"rw-id-bar\"><i data-pct=\"";
            out += &esc(&json!(js_num_value(nb4_math_max(&[js_num(Some(&json!(0))), js_num(Some(&json!(js_num_value(nb4_math_min(&[js_num(Some(&json!(100))), js_num(Some(&json!(js_num_value((js_num(Some(&json!(js_num_value(js_num(Some(&json!(js_num_value(js_num(Some(&({ let a = jget(rwVip.clone(), "progress"); if truthy(&a) { a } else { json!(0) } }))))))) / js_num(Some(&json!(10)))))))).floor()))))])))))]))));
            out += "\"></i></span><small>";
            out += &esc(&json!(locale_num(Some(&({ let a = json!(js_num_value((js_num(Some(&jget(rwVip.clone(), "totalTurnover")))).floor())); if truthy(&a) { a } else { json!(0) } })), en)));
            if truthy(&jget(rwVip.clone(), "next")) {
            out += " / ";
            out += &esc(&json!(locale_num(Some(&({ let a = jget(jget(rwVip.clone(), "next"), "min_turnover"); if truthy(&a) { a } else { json!(0) } })), en)));
            }
            out += "</small></span>\n        </a>\n        ";
            }
            out += "\n      </div>\n      <div class=\"rw-tiles\">\n        ";
            for c in jarr(rwCats.clone()) { let c = &c;
            n = json!(js_num_value(nb4_rw_sum(&rb, &jget((*c).clone(), "n"))));
            out += "\n        <a class=\"rw-tile rw-tile-";
            out += &esc(&jget((*c).clone(), "k"));
            out += "\" href=\"#rw-";
            out += &esc(&jget((*c).clone(), "k"));
            out += "\" data-rw-open=\"";
            out += &esc(&jget((*c).clone(), "k"));
            out += "\">\n          <span class=\"rw-tile-ico\"><img src=\"/img/rewards/tile-";
            out += &esc(&jget((*c).clone(), "img"));
            out += ".webp\" alt=\"\" width=\"52\" height=\"52\"><span class=\"rw-n\" data-reward-sum=\"";
            out += &esc(&json!(jarr(jget((*c).clone(), "n")).iter().map(|x| text(x)).collect::<Vec<_>>().join(",")));
            out += "\"";
            if truthy(&json!(!truthy(&n.clone()))) {
            out += " hidden";
            }
            out += ">";
            out += &esc(&n.clone());
            out += "</span></span>\n          <b>";
            out += &esc(&json!(t(&text(&jadd(json!("rwc_"), jget((*c).clone(), "k"))))));
            out += "</b>\n          <small>";
            out += &esc(&json!(t(&text(&jadd(jadd(json!("rwc_"), jget((*c).clone(), "k")), json!("_sub"))))));
            out += "</small>\n        </a>\n        ";
            }
            out += "\n      </div>\n    </div>\n\n    <!-- ১. দাবি করুন -->\n    <section class=\"rw-cat rw-cat-claim\" id=\"rw-claim\" data-rw-cat hidden>\n      <div class=\"rw-cat-head\"><a class=\"rw-cat-back\" href=\"#\" data-rw-back aria-label=\"";
            out += &esc(&json!(t("back")));
            out += "\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a><h2>";
            out += &esc(&json!(t("rwc_claim")));
            out += "</h2></div>\n      <div class=\"im76-8\">\n          <!-- লাকি হুইল -->\n          <a class=\"rw-row rw-hl\" href=\"/profile/wheel\" data-reward-modal=\"wheel\">\n            ";
            if truthy(&jget(rb.clone(), "luckyWheel")) {
            out += "<span class=\"rw-dot\" data-rw=\"luckyWheel\"></span>";
            }
            out += "\n            <div class=\"im76-5\">🎡</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-11\">";
            out += &esc(&json!(t("lucky_wheel")));
            out += "</div>\n              <div class=\"dz75-27\">";
            out += &esc(&json!(t("spin_daily_win_coins")));
            out += "</div>\n            </div>\n            <div class=\"rw-go ";
            out += &esc(&(if truthy(&jget(rb.clone(), "luckyWheel")) { json!("rw-claim") } else { json!("rw-gray") }));
            out += "\">";
            out += &esc(&(if truthy(&jget(rb.clone(), "luckyWheel")) { json!(t("claim_reward")) } else { json!("→") }));
            out += "</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/rewards\" data-reward-modal=\"egg\">\n            <span class=\"rf-dot\" data-rf-dot=\"egg\" hidden></span>\n            <div class=\"im76-5\"><img src=\"/img/rewards/egg.webp\" alt=\"\" width=\"32\" height=\"32\" loading=\"lazy\" data-fb=\"🥚\"></div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("rm_egg_title")));
            out += "</div>\n              <div class=\"dz75-45\">";
            out += &esc(&json!(t("rm_egg_desc")));
            out += "</div>\n              <div class=\"dz75-45 rc-cd\" data-rf-cd></div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/rewards\" data-reward-modal=\"red\">\n            <span class=\"rf-dot\" data-rf-dot=\"red\" hidden></span>\n            <div class=\"im76-5\"><img src=\"/img/rewards/packet.webp\" alt=\"\" width=\"32\" height=\"32\" loading=\"lazy\" data-fb=\"🧧\"></div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("rm_red_title")));
            out += "</div>\n              <div class=\"dz75-45\">";
            out += &esc(&json!(t("rm_red_desc")));
            out += "</div>\n              <div class=\"dz75-45 rc-cd\" data-rf-cd></div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n\n          <!-- সোনার ডিম -->\n          <div class=\"dz75-28 rw-hl\" id=\"goldenEggCard\" style=\"display:none\" aria-hidden=\"true\">\n            <span class=\"rw-dot\" id=\"goldenEggDot\" data-rw=\"goldenEgg\"";
            out += &text(&(if truthy(&jget(rb.clone(), "goldenEgg")) { json!("") } else { json!(" hidden") }));
            out += "></span>\n            <div class=\"im76-9\">\n              <div class=\"im76-5\">🥚</div>\n              <div class=\"im76-6\">\n                <div class=\"dz75-11\">";
            out += &esc(&json!(t("golden_egg")));
            out += "</div>\n                <div class=\"dz75-27\" id=\"goldenEggStatus\">";
            out += &esc(&json!(t("loading_dots")));
            out += "</div>\n              </div>\n              <button class=\"dz75-29\" id=\"goldenEggBtn\" type=\"button\" disabled>";
            out += &esc(&json!(t("crack_egg")));
            out += "</button>\n            </div>\n            <div class=\"dz75-30\" id=\"goldenEggGrid\"></div>\n            <div class=\"dz75-31\" id=\"goldenEggResult\"></div>\n          </div>\n\n          <!-- রেড কার্ড -->\n          <div class=\"dz75-32 rw-hl\" id=\"redCardCard\" style=\"display:none\" aria-hidden=\"true\">\n            <span class=\"rw-dot\" id=\"redCardDot\" data-rw=\"redPacket\"";
            out += &text(&(if truthy(&jget(rb.clone(), "redPacket")) { json!("") } else { json!(" hidden") }));
            out += "></span>\n            <div class=\"im76-5\">🧧</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-11\">";
            out += &esc(&json!(t("red_card")));
            out += "</div>\n              <div class=\"dz75-27\" id=\"redCardStatus\">";
            out += &esc(&json!(t("loading_dots")));
            out += "</div>\n            </div>\n            <button class=\"dz75-33\" id=\"redCardBtn\" type=\"button\" disabled>";
            out += &esc(&json!(t("open")));
            out += "</button>\n          </div>\n\n          <div class=\"rw-note\">";
            out += &esc(&json!(t("unlock_egg_card_notice")));
            out += "</div>\n\n          ";
            out += "\n          ";
            for x in jarr(Value::Array(vec![Value::Array(vec![json!("welcome"), json!(t("promo_1_title")), json!(t("promo_1_desc_long"))]), Value::Array(vec![json!("daily"), json!(t("promo_2_title")), json!(t("promo_2_desc_long"))]), Value::Array(vec![json!("friday"), json!(t("promo_3_title")), json!(t("promo_3_desc_long"))])])) { let x = &x;
            out += "\n          <a class=\"rw-row rw-hl\" href=\"/payment/deposit\" data-rm2=\"dep-";
            out += &esc(&jidx((*x).clone(), &json!(0)));
            out += "\">\n            <div class=\"im76-5\"><img src=\"/img/rewards/dep-";
            out += &esc(&jidx((*x).clone(), &json!(0)));
            out += "-s.webp\" alt=\"\" width=\"32\" height=\"32\" class=\"rw-dep-ico\" loading=\"lazy\"></div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&jidx((*x).clone(), &json!(1)));
            out += "</div>\n              <div class=\"dz75-45\">";
            out += &esc(&jidx((*x).clone(), &json!(2)));
            out += "</div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n          ";
            }
            out += "\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/freebet\" data-rm2=\"freebet\">\n            ";
            if truthy(&jget(rb.clone(), "freeBet")) {
            out += "<span class=\"rw-dot\" data-rw=\"freeBet\"></span>";
            }
            out += "\n            <div class=\"im76-5\">🎟️</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("fb_title")));
            out += "</div>\n              <div class=\"dz75-45\">";
            out += &esc(&json!(t("fb_sub")));
            out += "</div>\n            </div>\n            <div class=\"rw-go ";
            out += &esc(&(if truthy(&jget(rb.clone(), "freeBet")) { json!("rw-claim") } else { json!("rw-gray") }));
            out += "\">";
            out += &esc(&(if truthy(&jget(rb.clone(), "freeBet")) { json!(t("claim_reward")) } else { json!("→") }));
            out += "</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/missions\" data-rm2=\"missions\">\n            ";
            if truthy(&jget(rb.clone(), "missions")) {
            out += "<span class=\"rw-dot\" data-rw=\"missions\"></span>";
            }
            out += "\n            <div class=\"im76-5\">🎯</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&({ let a = json!(t("menu_missions")); if truthy(&a) { a } else { json!(t("missions_title_fallback")) } }));
            out += "</div>\n            </div>\n            <div class=\"rw-go ";
            out += &esc(&(if truthy(&jget(rb.clone(), "missions")) { json!("rw-claim") } else { json!("rw-gray") }));
            out += "\">";
            out += &esc(&(if truthy(&jget(rb.clone(), "missions")) { json!(t("claim_reward")) } else { json!("→") }));
            out += "</div>\n          </a>\n      </div>\n    </section>\n\n    <!-- ২. ক্যাশব্যাক -->\n    <section class=\"rw-cat rw-cat-cash\" id=\"rw-cash\" data-rw-cat hidden>\n      <div class=\"rw-cat-head\"><a class=\"rw-cat-back\" href=\"#\" data-rw-back aria-label=\"";
            out += &esc(&json!(t("back")));
            out += "\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a><h2>";
            out += &esc(&json!(t("rwc_cash")));
            out += "</h2></div>\n      <div class=\"im76-8\">\n          <a class=\"rw-row rw-hl\" href=\"/profile/cashback\" data-rm2=\"cashback\">\n            ";
            if truthy(&jget(rb.clone(), "cashback")) {
            out += "<span class=\"rw-dot\" data-rw=\"cashback\"></span>";
            }
            out += "\n            <div class=\"im76-5\">💸</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("cb_title")));
            out += "</div>\n            </div>\n            <div class=\"rw-go ";
            out += &esc(&(if truthy(&jget(rb.clone(), "cashback")) { json!("rw-claim") } else { json!("rw-gray") }));
            out += "\">";
            out += &esc(&(if truthy(&jget(rb.clone(), "cashback")) { json!(t("claim_reward")) } else { json!("→") }));
            out += "</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/periodic\" data-rm2=\"weekly\">\n            ";
            if truthy(&jget(rb.clone(), "periodic")) {
            out += "<span class=\"rw-dot\" data-rw=\"periodic\"></span>";
            }
            out += "\n            <div class=\"im76-5\">🗓️</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("per_weekly_cashback")));
            out += "</div>\n            </div>\n            <div class=\"rw-go ";
            out += &esc(&(if truthy(&jget(rb.clone(), "periodic")) { json!("rw-claim") } else { json!("rw-gray") }));
            out += "\">";
            out += &esc(&(if truthy(&jget(rb.clone(), "periodic")) { json!(t("claim_reward")) } else { json!("→") }));
            out += "</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/periodic\" data-rm2=\"monthly\">\n            <div class=\"im76-5\">🗓️</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("rm_mo_title")));
            out += "</div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n      </div>\n    </section>\n\n    <!-- ৩. টার্নওভার -->\n    <section class=\"rw-cat rw-cat-turn\" id=\"rw-turn\" data-rw-cat hidden>\n      <div class=\"rw-cat-head\"><a class=\"rw-cat-back\" href=\"#\" data-rw-back aria-label=\"";
            out += &esc(&json!(t("back")));
            out += "\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a><h2>";
            out += &esc(&json!(t("rwc_turn")));
            out += "</h2></div>\n    <!-- আজকের টার্নওভার + পরের টিয়ার (নতুন ডিজাইন; গণনা আগের মতোই, ক্লিকে দৈনিক টার্নওভার মডাল) -->\n    ";
            pct = json!(100);
            nextText = json!(t("arw_max_tier"));
            if truthy(&jget(get(&l, "reward").clone(), "nextTier")) {
            target = json!(js_num_value(js_num(Some(&jget(jget(get(&l, "reward").clone(), "nextTier"), "min_turnover")))));
            pct = json!(js_num_value(nb4_math_min(&[js_num(Some(&json!(100))), js_num(Some(&json!(js_num_value((js_num(Some(&json!(js_num_value(js_num(Some(&json!(js_num_value(js_num(Some(&jget(get(&l, "reward").clone(), "turnover"))) / js_num(Some(&target.clone())))))) * js_num(Some(&json!(100)))))))).floor()))))])));
            nextText = json!(js_replace(&text(&json!(js_replace(&text(&json!(t("arw_next_tier"))), "{target}", &text(&json!(locale_num(Some(&target.clone()), en)))))), "{bonus}", &text(&json!(locale_num(Some(&({ let a = jget(jget(get(&l, "reward").clone(), "nextTier"), "bonus_amount"); if truthy(&a) { a } else { json!(0) } })), en)))));
            }
            out += "\n    <a class=\"rw-tier rw-hl\" href=\"/profile/rewards\" data-reward-modal=\"daily\">\n      ";
            if truthy(&jget(rb.clone(), "sportsTurnover")) {
            out += "<span class=\"rw-dot\" data-rw=\"sportsTurnover\"></span>";
            }
            out += "\n      <div class=\"rw-tier-top\">\n        <div class=\"rw-tier-ico\">🏆</div>\n        <div class=\"rw-tier-head\">\n          <div class=\"rw-tier-lbl\">";
            out += &esc(&json!(t("todays_sports_turnover")));
            out += "</div>\n          <div class=\"rw-tier-num\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "reward").clone(), "turnover")), en)));
            out += "</div>\n        </div>\n        <div class=\"rw-tier-go\">→</div>\n      </div>\n      <!-- প্রোগ্রেস বার (অ্যানিমেশন profile-rewards.js: #turnoverProgressFill / #turnoverProgressPct) -->\n      <div class=\"rw-tier-bar\">\n        <i id=\"turnoverProgressFill\" data-target=\"";
            out += &esc(&pct.clone());
            out += "\"></i>\n        <b><span id=\"turnoverProgressPct\">0</span>%</b>\n      </div>\n      ";
            if truthy(&jget(get(&l, "reward").clone(), "nextTier")) {
            out += "\n      <div class=\"rw-tier-chips\">\n        <span class=\"rw-tier-pill\">";
            out += &esc(&nextText.clone());
            out += "</span>\n        <span class=\"rw-tier-chip\">🎯 ";
            out += &esc(&json!(locale_num(Some(&jget(jget(get(&l, "reward").clone(), "nextTier"), "min_turnover")), en)));
            out += "</span>\n        <span class=\"rw-tier-chip rw-tier-chip-gold\">🎁 ৳";
            out += &esc(&json!(locale_num(Some(&({ let a = jget(jget(get(&l, "reward").clone(), "nextTier"), "bonus_amount"); if truthy(&a) { a } else { json!(0) } })), en)));
            out += "</span>\n      </div>\n      ";
            } else {
            out += "\n      <div class=\"rw-tier-chips\"><span class=\"rw-tier-pill rw-tier-pill-max\">👑 ";
            out += &esc(&nextText.clone());
            out += "</span></div>\n      ";
            }
            out += "\n      ";
            if truthy(&json!(!truthy(&jget(get(&l, "reward").clone(), "currentTier")))) {
            out += "\n      <div class=\"rw-tier-hint\">💡 ";
            out += &esc(&json!(t("bet_more_for_reward")));
            out += "</div>\n      ";
            }
            out += "\n    </a>\n\n    <!-- বর্তমান প্রাপ্য বোনাস + ক্লেইম (টিয়ার না থাকলে কার্ড নেই; বার্তাটা উপরের টার্নওভার কার্ডে) -->\n    ";
            if truthy(&jget(get(&l, "reward").clone(), "currentTier")) {
            out += "\n    <div class=\"card dz75-21\">\n      <div class=\"card-body dz75-14\">\n        <div class=\"dz75-22\">";
            out += &esc(&json!(t("your_current_bonus")));
            out += "</div>\n        <div class=\"dz75-23\">\n          ";
            out += &esc(&jget(jget(get(&l, "reward").clone(), "currentTier"), "bonus_amount"));
            out += &esc(&json!(t("coins")));
            out += "</div>\n        ";
            if truthy(&jget(get(&l, "reward").clone(), "claimed")) {
            out += "\n          <button class=\"btn dz75-24\" disabled>\n            ";
            out += &esc(&json!(t("reward_claimed_today")));
            out += " (";
            out += &esc(&jget(get(&l, "reward").clone(), "claimedAmount"));
            out += " ";
            out += &esc(&json!(t("coins")));
            out += ")\n          </button>\n        ";
            } else {
            out += "\n          <form action=\"/profile/rewards/claim\" method=\"POST\">\n            <button type=\"submit\" class=\"btn btn-primary im76-7\">\n              ";
            out += &esc(&json!(t("claim_reward")));
            out += "\n            </button>\n          </form>\n        ";
            }
            out += "\n      </div>\n    </div>\n    ";
            }
            out += "\n      <div class=\"im76-8\">\n          <a class=\"rw-row rw-hl\" href=\"/profile/rewards\" data-reward-modal=\"daily\">\n            <div class=\"im76-5\">📈</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("rm_daily_title")));
            out += "</div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/loyalty\" data-reward-modal=\"vip\">\n            ";
            if truthy(&jget(rb.clone(), "loyalty")) {
            out += "<span class=\"rw-dot\" data-rw=\"loyalty\"></span>";
            }
            out += "\n            <div class=\"im76-5\">💎</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("loy_title")));
            out += "</div>\n              <div class=\"dz75-45\">";
            out += &esc(&json!(t("loy_your_points")));
            out += "</div>\n            </div>\n            <div class=\"rw-go ";
            out += &esc(&(if truthy(&jget(rb.clone(), "loyalty")) { json!("rw-claim") } else { json!("rw-gray") }));
            out += "\">";
            out += &esc(&(if truthy(&jget(rb.clone(), "loyalty")) { json!(t("claim_reward")) } else { json!("→") }));
            out += "</div>\n          </a>\n      </div>\n    <!-- টিয়ার তালিকা (আলাদা রাখা হয়েছে) -->\n    <div class=\"card rw-tiers\">\n      <div class=\"card-header rw-sec-head\"><span class=\"rw-sec-ico\" aria-hidden=\"true\">📊</span><span>";
            out += &esc(&json!(nb4_strip_lead(&text(&json!(string_of(Some(&json!(t("tier_list")))))))));
            out += "</span></div>\n      <div class=\"card-body dz75-35\">\n        <table class=\"dz75-36\">\n          <thead>\n            <tr class=\"dz75-37\">\n              <th class=\"dz75-38\">";
            out += &esc(&json!(t("daily_turnover")));
            out += "</th>\n              <th class=\"dz75-39\">";
            out += &esc(&json!(t("bonus_label")));
            out += "</th>\n            </tr>\n          </thead>\n          <tbody>\n            ";
            for tier in jarr(jget(get(&l, "reward").clone(), "tiers")) { let tier = &tier;
            reached = json!(jcmp(&jget(get(&l, "reward").clone(), "turnover"), &json!(js_num_value(js_num(Some(&jget((*tier).clone(), "min_turnover"))))), ">="));
            out += "\n              <tr class=\"dz75-37\">\n                <td class=\"rw-tier-td";
            out += &esc(&(if truthy(&reached.clone()) { json!(" rw-tier-td-hit") } else { json!("") }));
            out += "\">\n                  ";
            out += &esc(&(if truthy(&reached.clone()) { json!("✅ ") } else { json!("") }));
            out += &esc(&json!(locale_num(Some(&jget((*tier).clone(), "min_turnover")), en)));
            out += "+\n                </td>\n                <td class=\"dz75-40\">\n                  ৳";
            out += &esc(&json!(locale_num(Some(&({ let a = jget((*tier).clone(), "bonus_amount"); if truthy(&a) { a } else { json!(0) } })), en)));
            out += "</td>\n              </tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n    <p class=\"dz75-41\">\n      ";
            out += &esc(&json!(t("turnover_resets_midnight")));
            out += "<br>\n      ";
            out += &esc(&json!(t("sports_only_once_daily")));
            out += "\n    </p>\n    </section>\n\n    <!-- ৪. রেফার ও অর্জন -->\n    <section class=\"rw-cat rw-cat-more\" id=\"rw-more\" data-rw-cat hidden>\n      <div class=\"rw-cat-head\"><a class=\"rw-cat-back\" href=\"#\" data-rw-back aria-label=\"";
            out += &esc(&json!(t("back")));
            out += "\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a><h2>";
            out += &esc(&json!(t("rwc_more")));
            out += "</h2></div>\n  <!-- ==================== অ্যাচিভমেন্ট (নতুন ডিজাইন: সোনার ডিম/দৈনিক টার্নওভারের মতো ক্লিকে মডাল) ==================== -->\n    ";
            out += "\n    ";
            hasBadgePreview = ({ let a = ({ let a = json!(!strict_eq(Some(&json!(if l.get("badgesPreview").is_none() { "undefined" } else { jtypeof(get(&l, "badgesPreview")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "badgesPreview").clone() } else { a } }); if truthy(&a) { json!(jcmp(&jget(get(&l, "badgesPreview").clone(), "totalCount"), &json!(0), ">")) } else { a } });
            out += "\n    ";
            achTitle = json!(nb4_strip_lead(&text(&json!(string_of(Some(&json!(t("achievements_label"))))))));
            out += "\n    <a class=\"rw-ach rw-hl\" href=\"/profile/badges\" data-reward-modal=\"achievements\">\n      ";
            if truthy(&jget(rb.clone(), "badges")) {
            out += "<span class=\"rw-dot\" data-rw=\"badges\"></span>";
            }
            out += "\n      <div class=\"rw-ach-ico\">🏅</div>\n      <div class=\"rw-ach-main\">\n        <div class=\"rw-ach-title\">";
            out += &esc(&achTitle.clone());
            if truthy(&hasBadgePreview.clone()) {
            out += " <span class=\"rw-ach-count\">";
            out += &esc(&jget(get(&l, "badgesPreview").clone(), "earnedCount"));
            out += "/";
            out += &esc(&jget(get(&l, "badgesPreview").clone(), "totalCount"));
            out += "</span>";
            }
            out += "</div>\n        ";
            if truthy(&({ let a = hasBadgePreview.clone(); if truthy(&a) { json!(jcmp(&json!(jlen(&jget(get(&l, "badgesPreview").clone(), "earned")) as i64), &json!(0), ">")) } else { a } })) {
            out += "\n        <div class=\"rw-ach-strip\">\n          ";
            for b in jarr(jget(get(&l, "badgesPreview").clone(), "earned")) { let b = &b;
            out += "<span class=\"rw-ach-chip\" title=\"";
            out += &esc(&jget((*b).clone(), "name"));
            out += "\">";
            out += &esc(&jget((*b).clone(), "icon"));
            out += "</span>";
            }
            out += "\n        </div>\n        ";
            } else if truthy(&hasBadgePreview.clone()) {
            out += "\n        <div class=\"rw-ach-empty\">";
            out += &esc(&json!(t("no_badges_yet")));
            out += "</div>\n        ";
            }
            out += "\n      </div>\n      <div class=\"rw-ach-go\">→</div>\n    </a>\n    ";
            if truthy(&hasBadgePreview.clone()) {
            out += "\n    <script type=\"application/json\" id=\"rw-ach-data\">";
            out += &text(&json!(json_safe(json!({"title": achTitle.clone(), "viewAll": json!(nb4_strip_trail(&text(&json!(string_of(Some(&json!(t("view_all_arrow")))))))), "empty": json!(t("no_badges_yet")), "earnedCount": jget(get(&l, "badgesPreview").clone(), "earnedCount"), "totalCount": jget(get(&l, "badgesPreview").clone(), "totalCount"), "earned": Value::Array(jarr(jget(get(&l, "badgesPreview").clone(), "earned")).iter().map(|b| { json!({"icon": jget((*b).clone(), "icon"), "name": (if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("en")))); if truthy(&a) { jget((*b).clone(), "code") } else { a } })) { json!(t(&text(&jadd(json!("bdg_n_"), jget((*b).clone(), "code"))))) } else { jget((*b).clone(), "name") }), "desc": (if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("en")))); if truthy(&a) { jget((*b).clone(), "code") } else { a } })) { json!(t(&text(&jadd(json!("bdg_d_"), jget((*b).clone(), "code"))))) } else { jget((*b).clone(), "desc") })}) }).collect())}))));
            out += "</script>\n    ";
            }
            out += "\n      <div class=\"im76-8\">\n          <a class=\"rw-row rw-ref\" href=\"/profile/referral\" data-pm=\"referral\">\n            <div class=\"im76-5\">👥</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-11\">";
            out += &esc(&json!(t("referral_program")));
            out += "</div>\n              ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("referralSummary").is_none() { "undefined" } else { jtypeof(get(&l, "referralSummary")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "referralSummary").clone() } else { a } })) {
            out += "<div class=\"dz75-12\">";
            out += &esc(&jget(get(&l, "referralSummary").clone(), "totalInvites"));
            out += " ";
            out += &esc(&json!(t("invited_total_commission")));
            out += " ";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "referralSummary").clone(), "totalCommission")), en)));
            out += &esc(&json!(t("taka")));
            out += "</div>";
            }
            out += "\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n\n          <a class=\"rw-row\" href=\"/profile/contest\" data-rm2=\"contest\">\n            <div class=\"im76-5\">🤝</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(nb4_strip_lead(&text(&json!(string_of(Some(&json!(t("ct_title")))))))));
            out += "</div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n\n          <a class=\"rw-row\" href=\"/tournaments\" data-rm2=\"tournaments\">\n            <div class=\"im76-5\">🏟️</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("rm_tn_title")));
            out += "</div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n\n          <a class=\"rw-row rw-hl\" href=\"/profile/streak\" data-pm=\"streak\">\n            ";
            if truthy(&jget(rb.clone(), "streak")) {
            out += "<span class=\"rw-dot\" data-rw=\"streak\"></span>";
            }
            out += "\n            <div class=\"im76-5\">🔥</div>\n            <div class=\"im76-6\">\n              <div class=\"dz75-44\">";
            out += &esc(&json!(t("stk_title")));
            out += "</div>\n              <div class=\"dz75-45\">";
            out += &esc(&json!(t("stk_current")));
            out += "</div>\n            </div>\n            <div class=\"rw-go rw-gray\">→</div>\n          </a>\n      </div>\n    </section>\n\n  ";
            } else {
            out += "\n  <!-- ==================== অ্যাচিভমেন্ট (নতুন ডিজাইন: সোনার ডিম/দৈনিক টার্নওভারের মতো ক্লিকে মডাল) ==================== -->\n  ";
            out += "\n  ";
            hasBadgePreview = ({ let a = ({ let a = json!(!strict_eq(Some(&json!(if l.get("badgesPreview").is_none() { "undefined" } else { jtypeof(get(&l, "badgesPreview")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "badgesPreview").clone() } else { a } }); if truthy(&a) { json!(jcmp(&jget(get(&l, "badgesPreview").clone(), "totalCount"), &json!(0), ">")) } else { a } });
            out += "\n  ";
            achTitle = json!(nb4_strip_lead(&text(&json!(string_of(Some(&json!(t("achievements_label"))))))));
            out += "\n  <a class=\"rw-ach rw-hl\" href=\"/profile/badges\" data-reward-modal=\"achievements\">\n    <div class=\"rw-ach-ico\">🏅</div>\n    <div class=\"rw-ach-main\">\n      <div class=\"rw-ach-title\">";
            out += &esc(&achTitle.clone());
            if truthy(&hasBadgePreview.clone()) {
            out += " <span class=\"rw-ach-count\">";
            out += &esc(&jget(get(&l, "badgesPreview").clone(), "earnedCount"));
            out += "/";
            out += &esc(&jget(get(&l, "badgesPreview").clone(), "totalCount"));
            out += "</span>";
            }
            out += "</div>\n      ";
            if truthy(&({ let a = hasBadgePreview.clone(); if truthy(&a) { json!(jcmp(&json!(jlen(&jget(get(&l, "badgesPreview").clone(), "earned")) as i64), &json!(0), ">")) } else { a } })) {
            out += "\n      <div class=\"rw-ach-strip\">\n        ";
            for b in jarr(jget(get(&l, "badgesPreview").clone(), "earned")) { let b = &b;
            out += "<span class=\"rw-ach-chip\" title=\"";
            out += &esc(&jget((*b).clone(), "name"));
            out += "\">";
            out += &esc(&jget((*b).clone(), "icon"));
            out += "</span>";
            }
            out += "\n      </div>\n      ";
            } else if truthy(&hasBadgePreview.clone()) {
            out += "\n      <div class=\"rw-ach-empty\">";
            out += &esc(&json!(t("no_badges_yet")));
            out += "</div>\n      ";
            }
            out += "\n    </div>\n    <div class=\"rw-ach-go\">→</div>\n  </a>\n  ";
            if truthy(&hasBadgePreview.clone()) {
            out += "\n  <script type=\"application/json\" id=\"rw-ach-data\">";
            out += &text(&json!(json_safe(json!({"title": achTitle.clone(), "viewAll": json!(nb4_strip_trail(&text(&json!(string_of(Some(&json!(t("view_all_arrow")))))))), "empty": json!(t("no_badges_yet")), "earnedCount": jget(get(&l, "badgesPreview").clone(), "earnedCount"), "totalCount": jget(get(&l, "badgesPreview").clone(), "totalCount"), "earned": Value::Array(jarr(jget(get(&l, "badgesPreview").clone(), "earned")).iter().map(|b| { json!({"icon": jget((*b).clone(), "icon"), "name": (if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("en")))); if truthy(&a) { jget((*b).clone(), "code") } else { a } })) { json!(t(&text(&jadd(json!("bdg_n_"), jget((*b).clone(), "code"))))) } else { jget((*b).clone(), "name") }), "desc": (if truthy(&({ let a = json!(strict_eq(Some(&get(&l, "lang").clone()), Some(&json!("en")))); if truthy(&a) { jget((*b).clone(), "code") } else { a } })) { json!(t(&text(&jadd(json!("bdg_d_"), jget((*b).clone(), "code"))))) } else { jget((*b).clone(), "desc") })}) }).collect())}))));
            out += "</script>\n  ";
            }
            out += "\n\n  <!-- ==================== রেফারেল সামারি ==================== -->\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("referralSummary").is_none() { "undefined" } else { jtypeof(get(&l, "referralSummary")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "referralSummary").clone() } else { a } })) {
            out += "\n  <a class=\"rw-row rw-hl rw-ref\" href=\"/profile/referral\" data-pm=\"referral\">\n    <div class=\"im76-5\">👥</div>\n    <div class=\"im76-6\">\n      <div class=\"dz75-11\">";
            out += &esc(&json!(t("referral_program")));
            out += "</div>\n      <div class=\"dz75-12\">";
            out += &esc(&jget(get(&l, "referralSummary").clone(), "totalInvites"));
            out += " ";
            out += &esc(&json!(t("invited_total_commission")));
            out += " ";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "referralSummary").clone(), "totalCommission")), en)));
            out += &esc(&json!(t("taka")));
            out += "</div>\n    </div>\n    <div class=\"rw-go rw-gray\">→</div>\n  </a>\n  ";
            }
            out += "\n\n    <div class=\"card\"><div class=\"card-body dz75-42\">\n      ";
            out += &esc(&json!(t("reward_load_failed")));
            out += "\n    </div></div>\n  ";
            }
            out += "\n\n</div>\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "reward-fab", json!({}))));
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n\n";
            if truthy(&get(&l, "reward").clone()) {
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "reward-modal-assets", json!({}))));
            out += "\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "profile-modal-assets", json!({}))));
            out += "\n<script src=\"/js/reward-flows.js\"></script>\n<script src=\"/js/views/profile-rewards.js\"></script>\n";
            }
            out += "\n\n</body></html>\n";
            out
        }
        "profile-vip" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut isCurrent = Value::Null;
            let mut reached = Value::Null;
            let mut out = String::new();
            out += &text(&json!(inc(root, &l, lang, stamp, "head", json!({}))));
            out += "\n<style nonce=\"";
            out += &esc(&get(&l, "cspNonce").clone());
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz65-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz65-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz65-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz65-4 { background: linear-gradient(135deg,#f59e0b,#d97706); border-radius: 16px; padding: 24px; margin-bottom: 16px; text-align: center; }\n  .dz65-5 { color: var(--text-main); font-size: 22px; font-weight: 900; }\n  .dz65-6 { color: rgba(255,255,255,0.9); font-size: 13px; margin-top: 2px; }\n  .dz65-7 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 20px; margin-bottom: 16px; }\n  .dz65-8 { color: var(--text-muted); font-size: 13px; }\n  .dz65-9 { color: #f59e0b; font-size: 14px; font-weight: bold; }\n  .dz65-10 { background: rgba(255,255,255,0.1); border-radius: 20px; height: 14px; overflow: visible; }\n  .dz65-11 { width: 0%; height: 100%; border-radius: 20px; background: linear-gradient(90deg,#f59e0b,#fbbf24); transition: width 1s ease; }\n  .dz65-12 { position: absolute; top: -26px; left: 0%; transform: translateX(-50%); background: #1e293b; color: #fbbf24; font-size: 11px; font-weight: 800; padding: 2px 8px; border-radius: 8px; white-space: nowrap; border: 1px solid #f59e0b; transition: left 1s ease; }\n  .dz65-13 { position: absolute; top: -26px; right: 0; color: #4ade80; font-size: 12px; font-weight: 800; opacity: 0; transition: opacity .3s, transform .6s; pointer-events: none; }\n  .dz65-14 { color: var(--text-muted); font-size: 11px; text-align: center; margin-top: 2px; }\n  .dz65-15 { color: #f59e0b; font-weight: bold; }\n  .dz65-16 { color: var(--text-muted); font-size: 12px; text-align: center; margin-top: 8px; }\n  .dz65-17 { color: var(--text-main); }\n  .dz65-18 { color: #f59e0b; }\n  .dz65-19 { color: #10b981; font-size: 13px; text-align: center; font-weight: bold; margin-top: 8px; }\n  .dz65-20 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; }\n  .dz65-21 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz65-22 { color: var(--text-muted); font-size: 11px; margin-top: 2px; }\n  .dz65-23 { color: #10b981; font-size: 12px; font-weight: bold; }\n  .dz65-24 { color: var(--text-muted); font-size: 10px; }\n  .dz65-25 { color: var(--text-muted); font-size: 11px; }\n  .dz65-26 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  .dz65-27 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im66-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im66-2 { font-size: 44px; margin-bottom: 4px; }\n  .im66-3 { display: flex; justify-content: space-between; margin-bottom: 8px; }\n  .im66-4 { position: relative; margin: 14px 0 6px; }\n  .im66-5 { text-align: right; }\n</style>\n\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "navbar", json!({}))));
            out += "\n<div class=\"container dz65-1\">\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "flash", json!({}))));
            out += "\n\n  ";
            if truthy(&({ let a = json!(!strict_eq(Some(&json!(if l.get("loadError").is_none() { "undefined" } else { jtypeof(get(&l, "loadError")) })), Some(&json!("undefined")))); if truthy(&a) { get(&l, "loadError").clone() } else { a } })) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &esc(&json!(t("common_stats_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im66-1\">\n    <a class=\"dz65-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz65-3\">";
            out += &esc(&json!(t("vip_program")));
            out += "</h1>\n  </div>\n\n  ";
            if truthy(&get(&l, "vip").clone()) {
            out += "\n    <!-- বর্তমান ";
            out += &esc(&json!(t("level_paren")));
            out += " কার্ড -->\n    <div class=\"dz65-4\">\n      <div class=\"im66-2\">👑</div>\n      <div class=\"dz65-5\">";
            out += &esc(&jget(jget(get(&l, "vip").clone(), "current"), "name"));
            out += "</div>\n      <div class=\"dz65-6\">";
            out += &esc(&json!(t("vip_level")));
            out += " ";
            out += &esc(&jget(get(&l, "vip").clone(), "level"));
            out += "</div>\n    </div>\n\n    <link rel=\"stylesheet\" href=\"/css/vip-scratch.css\">\n    ";
            out += &text(&json!(inc(root, &l, lang, stamp, "vip-scratch-cards", json!({"cards": ({ let a = get(&l, "cards").clone(); if truthy(&a) { a } else { Value::Array(vec![]) } })}))));
            out += "\n\n    <!-- প্রোগ্রেস -->\n    <div class=\"dz65-7\" id=\"vipProgressBox\" data-progress=\"";
            out += &esc(&jget(get(&l, "vip").clone(), "progress"));
            out += "\" data-total-turnover=\"";
            out += &esc(&jget(get(&l, "vip").clone(), "totalTurnover"));
            out += "\" data-to-next=\"";
            out += &esc(&jget(get(&l, "vip").clone(), "toNext"));
            out += "\" data-next-name=\"";
            out += &esc(&(if truthy(&jget(get(&l, "vip").clone(), "next")) { jget(jget(get(&l, "vip").clone(), "next"), "name") } else { json!("") }));
            out += "\" data-is-max=\"";
            out += &esc(&(if truthy(&jget(get(&l, "vip").clone(), "next")) { json!("0") } else { json!("1") }));
            out += "\">\n      <div class=\"im66-3\">\n        <span class=\"dz65-8\">";
            out += &esc(&json!(t("total_turnover")));
            out += "</span>\n        <span class=\"dz65-9\" id=\"vipTurnoverText\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "vip").clone(), "totalTurnover")), en)));
            out += "</span>\n      </div>\n\n      <!-- বার + ভাসমান সংখ্যা -->\n      <div class=\"im66-4\">\n        <div class=\"dz65-10\">\n          <div class=\"dz65-11\" id=\"vipProgressFill\"></div>\n        </div>\n        <!-- ভাসমান প্রোগ্রেস নাম্বার -->\n        <div class=\"dz65-12\" id=\"vipProgressFloat\">\n          0 / 1000\n        </div>\n        <!-- +পরিমাণ পপ-আপ (লাইভ বৃদ্ধি দেখানোর জন্য) -->\n        <div class=\"dz65-13\" id=\"vipDeltaPop\">+0</div>\n      </div>\n\n      <div class=\"dz65-14\">\n        ";
            out += &esc(&json!(t("progress_label")));
            out += " <span class=\"dz65-15\" id=\"vipProgressNum\">0</span> / ";
            out += &esc(&json!(t("vip_progress_max")));
            out += "\n      </div>\n\n      ";
            if truthy(&jget(get(&l, "vip").clone(), "next")) {
            out += "\n        <div class=\"dz65-16\">\n          ";
            out += &esc(&json!(t("next_level")));
            out += " <strong class=\"dz65-17\">";
            out += &esc(&jget(jget(get(&l, "vip").clone(), "next"), "name"));
            out += "</strong> ";
            out += &esc(&json!(t("need_more")));
            out += "\n          <strong class=\"dz65-18\" id=\"vipToNextText\">";
            out += &esc(&json!(locale_num(Some(&jget(get(&l, "vip").clone(), "toNext")), en)));
            out += "</strong> ";
            out += &esc(&json!(t("turnover_required")));
            out += "\n        </div>\n      ";
            } else {
            out += "\n        <div class=\"dz65-19\" id=\"vipMaxMsg\">";
            out += &esc(&json!(t("max_vip_reached")));
            out += "</div>\n      ";
            }
            out += "\n    </div>\n\n    <!-- সব ";
            out += &esc(&json!(t("level_paren")));
            out += " তালিকা -->\n    <div class=\"dz65-20\">\n      <div class=\"dz65-21\">";
            out += &esc(&json!(t("vip_levels")));
            out += "</div>\n      ";
            for lv in jarr(jget(get(&l, "vip").clone(), "levels")) { let lv = &lv;
            isCurrent = json!(strict_eq(Some(&jget((*lv).clone(), "level")), Some(&jget(get(&l, "vip").clone(), "level"))));
            reached = json!(jcmp(&jget(get(&l, "vip").clone(), "totalTurnover"), &json!(js_num_value(js_num(Some(&jget((*lv).clone(), "min_turnover"))))), ">="));
            out += "\n        <div style=\"display:flex;justify-content:space-between;align-items:center;padding:12px;margin-bottom:8px;border-radius:10px;background:";
            out += &esc(&(if truthy(&isCurrent.clone()) { json!("rgba(245,158,11,0.15)") } else { json!("rgba(255,255,255,0.03)") }));
            out += ";border:1px solid ";
            out += &esc(&(if truthy(&isCurrent.clone()) { json!("#f59e0b") } else { json!("transparent") }));
            out += ";\">\n          <div>\n            <div style=\"color:";
            out += &esc(&(if truthy(&reached.clone()) { json!("var(--text-main)") } else { json!("var(--text-muted)") }));
            out += ";font-size:14px;font-weight:bold;\">\n              ";
            out += &esc(&(if truthy(&reached.clone()) { json!("✅") } else { json!("🔒") }));
            out += " ";
            out += &esc(&jget((*lv).clone(), "name"));
            out += " (";
            out += &esc(&json!(t("level_paren")));
            out += " ";
            out += &esc(&jget((*lv).clone(), "level"));
            out += ")\n            </div>\n            <div class=\"dz65-22\">\n              ";
            out += &esc(&json!(t("turnover_label")));
            out += " ";
            out += &esc(&json!(locale_num(Some(&jget((*lv).clone(), "min_turnover")), en)));
            out += "\n            </div>\n          </div>\n          <div class=\"im66-5\">\n            ";
            if truthy(&json!(jcmp(&jget((*lv).clone(), "upgrade_bonus"), &json!(0), ">"))) {
            out += "\n              <div class=\"dz65-23\">+";
            out += &esc(&jget((*lv).clone(), "upgrade_bonus"));
            out += "</div>\n              <div class=\"dz65-24\">";
            out += &esc(&json!(t("upgrade_bonus")));
            out += "</div>\n            ";
            } else {
            out += "\n              <div class=\"dz65-25\">";
            out += &esc(&json!(t("starting_level")));
            out += "</div>\n            ";
            }
            out += "\n          </div>\n        </div>\n      ";
            }
            out += "\n    </div>\n\n    <p class=\"dz65-26\">\n      ";
            out += &esc(&json!(t("vip_note_1")));
            out += "<br>\n      ";
            out += &esc(&json!(t("vip_note_2")));
            out += "\n    </p>\n\n  ";
            } else {
            out += "\n    <div class=\"dz65-27\">\n      ";
            out += &esc(&json!(t("vip_load_failed")));
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n\n";
            if truthy(&get(&l, "vip").clone()) {
            out += "\n<script src=\"/js/views/profile-vip.js\"></script>\n";
            }
            out += "\n\n<script src=\"/js/vip-scratch.js\"></script>\n";
            out += &text(&json!(inc(root, &l, lang, stamp, "bottom-nav", json!({}))));
            out += "\n</body></html>\n";
            out
        }
        "partials-floating-promo" => {
            let mut out = String::new();
            if !truthy(get(&l, "isAgentUser")) {
            out += "<!-- ভাসমান প্রোমো + প্যানেল + দৈনিক রিওয়ার্ড (গ্লাস মডাল) -->\n";
            let popup_lang = if get(&l, "lang").as_str() == Some("en") { "en" } else { "bn" };
            let popup_images: Vec<String> = (1..=4).map(|n| format!("/images/popups/offer-{n}-{popup_lang}.webp")).collect();
            let mut popup_words = serde_json::Map::new();
            for k in ["taken", "locked", "claim", "wait", "won", "done", "problem", "pick", "egg_taken", "egg_locked", "egg_more"] { popup_words.insert(k.into(), json!(t(&format!("drp_{k}")))); }
            let popup_words = Value::Object(popup_words);
            out += "\n\n<style nonce=\"";
            out += &esc(get(&l, "cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz2-1 { left: 20px; top: 6px; }\n  .dz2-2 { right: 20px; top: 0px; }\n  .dz2-3 { left: 50%; top: -8px; transform: translateX(-50%); }\n  #lpPromo { position: fixed; right: 12px; bottom: 100px; z-index: 9990; width: 60px; height: 60px; cursor: pointer; animation: lpFloat 3s ease-in-out infinite; }\n  #lpPromo.hide { display: none !important; }\n  @keyframes lpFloat { 0%,100%{transform:translateY(0);} 50%{transform:translateY(-9px);} }\n  #lpPromo .lp-pack { width: 60px; height: 60px; border-radius: 14px; background: radial-gradient(circle at 32% 26%, #ff6b6b, #c81d1d); box-shadow: 0 6px 16px rgba(200,29,29,0.55); display: flex; align-items: center; justify-content: center; font-size: 30px; border: 2px solid rgba(255,255,255,0.3); }\n  #lpPromo .lp-dot { position: absolute; top: -3px; right: -3px; width: 14px; height: 14px; background: #f59e0b; border-radius: 50%; border: 2px solid #111; }\n  #lpPanel { position: fixed; right: 10px; bottom: 90px; z-index: 10005; width: 76px; max-height: 70vh; background: rgba(20,20,20,0.92); box-shadow: 0 8px 28px rgba(0,0,0,0.55); border-radius: 18px; transform: translateX(140%); transition: transform .35s ease; display: flex; flex-direction: column; padding: 48px 0 10px; overflow-y: auto; }\n  #lpPanel.open { transform: translateX(0); }\n  #lpPanel .lp-top { position: absolute; top: 8px; left: 0; right: 0; display: flex; justify-content: space-around; align-items: center; }\n  #lpPanel .lp-top button { width: 30px; height: 30px; border-radius: 50%; border: none; font-size: 15px; color: #fff; cursor: pointer; }\n  #lpPanel .lp-close { background: #6b7280; }\n  #lpPanel .lp-up { background: linear-gradient(135deg,#f97316,#ea580c); }\n  #lpPanel .lp-item { display: flex; flex-direction: column; align-items: center; gap: 3px; text-decoration: none; padding: 7px 4px; background: none; border: none; cursor: pointer; }\n  #lpPanel .lp-icon { width: 46px; height: 46px; border-radius: 12px; display: flex; align-items: center; justify-content: center; font-size: 24px; box-shadow: 0 4px 12px rgba(0,0,0,0.4); }\n  #lpPanel .lp-label { color: #fff; font-size: 9px; font-weight: 600; text-align: center; }\n  .lp-ic-trophy { background: linear-gradient(135deg,#fbbf24,#d97706); }\n  .lp-ic-wheel  { background: linear-gradient(135deg,#dc2626,#7f1d1d); }\n  .lp-ic-egg    { background: linear-gradient(135deg,#a855f7,#6b21a8); }\n  .lp-ic-packet { background: linear-gradient(135deg,#ef4444,#991b1b); }\n\n  /* ===== Popup modal: responsive 320px -> 3200px, WebP-ready image ===== */\n  /* ফ্রেম/ওভারলে/অ্যানিমেশন — মানগুলো অ্যাডমিন সেটিংস থেকে JS দিয়ে CSS ভেরিয়েবলে বসে (/admin/popups) */\n  #lpPopup { position: fixed; inset: 0; background: rgba(0,0,0,var(--pp-overlay, 0.55)); backdrop-filter: blur(var(--pp-blur, 8px)); -webkit-backdrop-filter: blur(var(--pp-blur, 8px)); z-index: 10010; display: none; align-items: var(--pp-align, center); justify-content: center; padding: 22px; }\n  #lpPopup .pp-box { background: var(--pp-bg, linear-gradient(180deg, rgba(10,30,30,.72), rgba(5,10,14,.84))); -webkit-backdrop-filter: blur(24px) saturate(1.6); backdrop-filter: blur(24px) saturate(1.6); border-radius: var(--pp-radius, 26px); border: var(--pp-bw, 1.5px) solid var(--pp-bc, rgba(125,245,220,.55)); box-shadow: 0 24px 70px rgba(0,0,0,.6), 0 0 46px rgba(0,212,154,.28), inset 0 1px 0 rgba(255,255,255,.25); max-width: min(var(--pp-maxw, 480px), 95vw, var(--pp-vhw, 95vw)); width: 100%; max-height: 88vh; position: relative; overflow: hidden; display: flex; flex-direction: column; margin: 0 auto; }\n  @media (prefers-reduced-motion: no-preference) {\n    #lpPopup .pp-box { animation: ppIn .5s cubic-bezier(.2,1.2,.35,1) both; }\n    @keyframes ppIn { from { opacity: 0; transform: translateY(34px) scale(.92); } }\n  }\n  #lpPopup .pp-scroll { overflow-y: auto; flex: 1; }\n  #lpPopup .pp-media { width: 100%; overflow: hidden; }\n  #lpPopup .pp-media.fixed { aspect-ratio: var(--pp-ratio); }\n  #lpPopup .pp-link { display: block; width: 100%; height: 100%; }\n  #lpPopup .pp-img {\n    width: 100%;\n    height: auto;\n    display: block;\n    image-rendering: -webkit-optimize-contrast;\n    image-rendering: crisp-edges;\n  }\n  #lpPopup .pp-media.fixed .pp-img { height: 100%; object-fit: var(--pp-fit, cover); }\n  @keyframes ppFade { from { opacity: 0; } to { opacity: 1; } }\n  @keyframes ppZoom { from { opacity: 0; transform: scale(0.9); } to { opacity: 1; transform: scale(1); } }\n  @keyframes ppSlide { from { opacity: 0; transform: translateX(28px); } to { opacity: 1; transform: translateX(0); } }\n  #lpPopup .pp-anim-fade .pp-media { animation: ppFade 0.35s ease both; }\n  #lpPopup .pp-anim-zoom .pp-media { animation: ppZoom 0.35s ease both; }\n  #lpPopup .pp-anim-slide .pp-media { animation: ppSlide 0.35s ease both; }\n  #lpPopup .pp-caption { padding: 14px 18px 4px; text-align: center; }\n  #lpPopup .pp-caption h2 { font-size: 17px; font-weight: 800; margin: 0 0 5px; color: var(--pp-fg, #fff) !important; -webkit-text-fill-color: var(--pp-fg, #fff) !important; background: none !important; }\n  #lpPopup .pp-caption p { font-size: 13px; margin: 0; color: var(--pp-fg, #c9f2e8) !important; -webkit-text-fill-color: var(--pp-fg, #c9f2e8) !important; line-height: 1.5; }\n\n  /* ===== Cross / close button ===== */\n  #lpPopup button.pp-close, .dr-overlay button.dr-close, .lpFrame-box button.lpFrame-close { position: absolute; top: 12px; right: 12px; width: 36px; height: 36px; min-width: 0 !important; min-height: 0 !important; padding: 0 !important; display: grid; place-items: center; color: #fff !important; background: rgba(6,16,18,.55) !important; -webkit-backdrop-filter: blur(10px); backdrop-filter: blur(10px); border: 1px solid rgba(255,255,255,.4) !important; border-radius: 50%; font-size: 20px; line-height: 1; cursor: pointer; z-index: 6; box-shadow: 0 4px 14px rgba(0,0,0,.35); transition: transform .25s ease; }\n  #lpPopup .pp-close:hover { transform: rotate(90deg); }\n\n  #lpPopup .pp-actions { display: flex; gap: 10px; padding: 12px 14px 14px; }\n  #lpPopup .pp-actions button { flex: 1; padding: 12px; min-height: 48px; border-radius: 14px; font-size: 15px; font-weight: 800; cursor: pointer; }\n  #lpPopup .pp-actions .pp-prev { color: #fff !important; background: rgba(13,26,30,.6) !important; border: 1.5px solid #2fb2f0 !important; }\n  #lpPopup .pp-actions .pp-next, #lpPopup .pp-actions .pp-next * { color: #03181a !important; -webkit-text-fill-color: #03181a !important; }\n  #lpPopup .pp-actions .pp-next { background: linear-gradient(100deg, #00d49a, #2fb2f0) !important; border: 0 !important; box-shadow: 0 6px 18px rgba(0,212,154,.32); }\n  #lpPopup .pp-dots { display: flex; justify-content: center; gap: 6px; padding: 12px 0 2px; }\n  #lpPopup .pp-dots span { width: 7px; height: 7px; border-radius: 7px; background: rgba(255,255,255,.35); transition: width .3s; }\n  #lpPopup .pp-dots span.on { width: 22px; background: linear-gradient(90deg, #00d49a, #2fb2f0); }\n\n  .dr-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.55); backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); z-index: 10020; display: none; align-items: center; justify-content: center; padding: 18px; }\n  .dr-box { position: relative; max-width: 360px; width: 100%; border-radius: 26px; overflow: hidden; border: 1.5px solid rgba(255,216,107,.55); box-shadow: 0 24px 70px rgba(0,0,0,.6), inset 0 1px 0 rgba(255,255,255,.3); -webkit-backdrop-filter: blur(24px) saturate(1.5); backdrop-filter: blur(24px) saturate(1.5); }\n  .dr-red { background: radial-gradient(circle at 50% 0%, rgba(214,31,49,.86), rgba(74,8,18,.88) 75%); padding: 18px 16px 20px; }\n  .dr-egg { background: radial-gradient(circle at 50% 0%, rgba(120,92,18,.84), rgba(20,16,6,.9) 75%); padding: 18px 16px 20px; }\n  .dr-banner-wrap{position:relative;text-align:center;margin-bottom:4px;}\n  .dr-crown{font-size:34px;filter:drop-shadow(0 3px 4px rgba(0,0,0,.4));margin-bottom:-8px;}\n  .dr-banner { background: linear-gradient(180deg,#ff4d4d,#d61f1f); color: #fff; font-weight: 800; font-size: 17px; text-align: center; padding: 9px 0; border-radius: 30px; margin: 0 auto 6px; max-width: 70%; border: 2px solid #ffd06b; }\n  .dr-subtitle { color: #ffe08a; font-size: 13px; text-align: center; font-weight: 700; margin: 8px 6px 12px; line-height: 1.5; }\n  .dr-timer { display: flex; justify-content: center; align-items: center; gap: 6px; margin-bottom: 14px; }\n  .dr-timer .t-label { color: #ffe08a; font-size: 11px; margin-right: 4px; }\n  .dr-timer .t-cell { background: #fff; color: #c81d1d; font-weight: 800; font-size: 18px; border-radius: 7px; padding: 4px 9px; min-width: 36px; text-align: center; }\n  .dr-timer .t-colon { color: #fff; font-weight: 800; }\n  .dr-bigpack { text-align: center; font-size: 110px; line-height: 1; margin: 6px 0 4px; }\n\n  /* সোনার ডিম — লাল স্ট্যান্ডে বসানো ডিম */\n  .dr-eggs { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin: 10px 0 10px; }\n  .dr-egg-item { position: relative; aspect-ratio: 3/4.4; display: flex; flex-direction: column; align-items: center; justify-content: flex-end; cursor: pointer; }\n  .dr-egg-item .egg-glow{ position:absolute; top:2px; left:50%; transform:translateX(-50%); width:60%; height:55%; background:radial-gradient(circle,rgba(255,215,120,.55),rgba(255,215,120,0) 70%); border-radius:50%; }\n  .dr-egg-item .egg-emoji { font-size: 34px; position:relative; z-index:2; filter:drop-shadow(0 3px 3px rgba(0,0,0,.5)); }\n  .dr-egg-item .egg-stand{ width:70%; height:14px; background:linear-gradient(180deg,#c81d1d,#7f1d1d); border-radius:6px 6px 3px 3px; margin-top:-6px; box-shadow:0 3px 6px rgba(0,0,0,.5); position:relative; z-index:1; }\n  .dr-egg-item.opened .egg-emoji { font-size: 22px; opacity: .5; }\n  .dr-egg-item .egg-amt { display: none; font-size: 13px; font-weight: 800; color: #ffd700; margin-top: 2px; }\n  .dr-egg-item.opened .egg-amt { display: block; }\n  .dr-egg-item.win .egg-amt { color: #4ade80; font-size: 15px; }\n\n  /* লাল প্যাকেট — টাকা সহ স্তুপাকার প্যাকেট */\n  .dr-red-stack{ position:relative; width:220px; height:220px; margin:4px auto 10px; }\n  .dr-red-stack .env{ position:absolute; width:150px; height:190px; left:50%; top:50%; border-radius:14px; background:linear-gradient(180deg,#ff6b6b,#c81d1d); border:2px solid #ffd06b; box-shadow:0 8px 18px rgba(0,0,0,.4); }\n  .dr-red-stack .env::after{ content:''; position:absolute; left:50%; top:52%; transform:translate(-50%,-50%); width:38px; height:38px; border-radius:50%; background:radial-gradient(circle at 35% 30%,#ffe9a8,#d4a11a); border:2px solid #fff3cf; }\n  .dr-red-stack .env.e1{ transform:translate(-50%,-50%) rotate(-18deg) translateX(-46px); z-index:1; opacity:.9;}\n  .dr-red-stack .env.e2{ transform:translate(-50%,-50%) rotate(18deg) translateX(46px); z-index:1; opacity:.9;}\n  .dr-red-stack .env.e3{ transform:translate(-50%,-50%); z-index:3; }\n  .dr-red-stack .coin{ position:absolute; width:26px; height:26px; border-radius:50%; background:radial-gradient(circle at 35% 30%,#ffe9a8,#d4a11a); border:2px solid #fff3cf; box-shadow:0 3px 6px rgba(0,0,0,.4); z-index:4; }\n\n  .dr-claim { display: block; width: 86%; margin: 6px auto 4px; padding: 13px; border: none; border-radius: 30px; background: linear-gradient(180deg,#ffd86b,#f0a91e); color: #7a3e00; font-size: 16px; font-weight: 800; cursor: pointer; }\n  .dr-claim:disabled { opacity: .6; }\n  .dr-hint { text-align: center; color: #ffe08a; font-size: 11px; margin-top: 6px; }\n  .dr-success { text-align: center; color: #4ade80; font-size: 16px; font-weight: 800; margin: 8px 0; }\n\n  .lpFrame-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.55); backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px); z-index: 10030; display: none; align-items: center; justify-content: center; padding: 14px; }\n  .lpFrame-box { position: relative; width: 100%; max-width: 420px; height: 80vh; background: #14151a; border-radius: 18px; overflow: hidden; box-shadow: 0 12px 40px rgba(0,0,0,0.6); }\n  .lpFrame-box iframe { width: 100%; height: 100%; border: none; }\n</style>\n\n<div id=\"lpPopup\"><div class=\"pp-box\"><button class=\"pp-close\" id=\"lpPopClose\">×</button><div class=\"pp-scroll\"><div id=\"lpPopupBody\"></div><div class=\"pp-dots\" id=\"lpPopupDots\"></div></div><div class=\"pp-actions\"><button class=\"pp-prev\" id=\"lpPopPrev\">";
            out += &esc(&json!(t("previous")));
            out += "</button><button class=\"pp-next\" id=\"lpPopNext\">";
            out += &esc(&json!(t("next")));
            out += "</button></div></div></div>\n\n<div class=\"dr-overlay\" id=\"drRedOverlay\"><div class=\"dr-box dr-red\"><button class=\"dr-close\" id=\"drRedClose\">×</button><div class=\"dr-banner-wrap\"><div class=\"dr-crown\">👑</div><div class=\"dr-banner\">";
            out += &esc(&json!(t("prize")));
            out += "</div></div><div class=\"dr-subtitle\">";
            out += &esc(&json!(t("red_packet_desc")));
            out += "</div><div class=\"dr-timer\"><span class=\"t-label\">";
            out += &esc(&json!(t("time_remaining")));
            out += "</span><span class=\"t-cell\" id=\"drRedH\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drRedM\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drRedS\">00</span></div><div class=\"dr-red-stack\"><div class=\"env e1\"></div><div class=\"env e2\"></div><div class=\"env e3\"></div><div class=\"coin dz2-1\"></div><div class=\"coin dz2-2\"></div><div class=\"coin dz2-3\"></div></div><div id=\"drRedResult\"></div><button class=\"dr-claim\" id=\"drRedBtn\">";
            out += &esc(&json!(t("claim")));
            out += "</button><div class=\"dr-hint\">";
            out += &esc(&json!(t("claim_once_per_day")));
            out += "</div></div></div>\n\n<div class=\"dr-overlay\" id=\"drEggOverlay\"><div class=\"dr-box dr-egg\"><button class=\"dr-close\" id=\"drEggClose\">×</button><div class=\"dr-banner-wrap\"><div class=\"dr-crown\">👑</div><div class=\"dr-banner\">";
            out += &esc(&json!(t("prize")));
            out += "</div></div><div class=\"dr-subtitle\">";
            out += &esc(&json!(t("golden_egg_desc")));
            out += "</div><div class=\"dr-timer\"><span class=\"t-label\">";
            out += &esc(&json!(t("time_remaining")));
            out += "</span><span class=\"t-cell\" id=\"drEggH\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drEggM\">00</span><span class=\"t-colon\">:</span><span class=\"t-cell\" id=\"drEggS\">00</span></div><div class=\"dr-eggs\" id=\"drEggGrid\"></div><div id=\"drEggResult\"></div><div class=\"dr-hint\" id=\"drEggHint\">";
            out += &esc(&json!(t("tap_an_egg")));
            out += "</div></div></div>\n\n<div class=\"lpFrame-overlay\" id=\"lpFrameOverlay\"><div class=\"lpFrame-box\"><button class=\"lpFrame-close\" id=\"lpFrameClose\">×</button><iframe id=\"lpFrame\" src=\"about:blank\"></iframe></div></div>\n\n<div id=\"lpPanel\"><div class=\"lp-top\"><button class=\"lp-close\" id=\"lpBtnClose\">×</button><button class=\"lp-up\" id=\"lpBtnUp\">⌃</button></div>\n<button class=\"lp-item\" id=\"lpBtnTour\"><div class=\"lp-icon lp-ic-trophy\">🏆</div><div class=\"lp-label\">";
            out += &esc(&json!(t("tournaments")));
            out += "</div></button>\n<button class=\"lp-item\" id=\"lpBtnWheel\"><div class=\"lp-icon lp-ic-wheel\">🎡</div><div class=\"lp-label\">";
            out += &esc(&json!(t("lucky_spin")));
            out += "</div></button>\n<button class=\"lp-item\" id=\"lpBtnEgg\"><div class=\"lp-icon lp-ic-egg\">🥚</div><div class=\"lp-label\">";
            out += &esc(&json!(t("golden_egg")));
            out += "</div></button>\n<button class=\"lp-item\" id=\"lpBtnRed\"><div class=\"lp-icon lp-ic-packet\">🧧</div><div class=\"lp-label\">";
            out += &esc(&json!(t("red_packet")));
            out += "</div></button></div>\n\n<div id=\"lpPromo\"><div class=\"lp-dot\"></div><div class=\"lp-pack\">🧧</div></div>\n\n<script src=\"/js/vendor/confetti.browser.js\"></script>\n<script type=\"application/json\" id=\"partials-floating-promoConfig\">";
            out += &json_safe(json!({"images": popup_images, "titles": (1..=4).map(|n| t(&format!("pp_pop_{n}"))).collect::<Vec<_>>(), "words": popup_words, "popup": if truthy(get(&l, "promoPopup")) { get(&l, "promoPopup").clone() } else { Value::Null }}));
            out += "</script>\n<script src=\"/js/views/partials-floating-promo.js?v=";
            out += &esc(&json!(or(get(&l, "assetVersion"), "dev")));
            out += "\"></script>\n\n";
            }
            out
        }
        "partials-footer" => {
            let mut out = String::new();
            out += "<style nonce=\"";
            out += &esc(get(&l, "cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz3-1 { background: var(--bg-surface); border-top: 1px solid var(--border-glass); color: var(--text-muted); padding: 10px 10px 0; margin-top: 12px; }\n  .dz3-2 { max-width: 900px; margin: 0 auto; }\n  .dz3-3 { text-align: center; }\n  .dz3-4 { font-size: 1.3rem; font-weight: 700; margin: 0; }\n  /* লোগো সারি: 18+ বাঁয়ে, লোগো মাঝে, লাইসেন্স ডানে — আলাদা সারির জায়গা বাঁচে */\n  .dz3-logo-row { display: flex; align-items: center; justify-content: center; gap: 10px; margin-bottom: 4px; }\n  .dz3-5 { display: flex; flex-wrap: wrap; gap: 0 4px; justify-content: center; align-items: center; margin-bottom: 6px; line-height: 1.3; }\n  .dz3-6 { display: flex; gap: 8px; justify-content: center; margin-bottom: 8px; }\n  .dz3-7 { padding: 3px 8px; font-size: 9.5px; font-weight: 600; line-height: 1.3; border-radius: 8px; }\n  body footer .footer-18plus { width: 26px; height: 26px; font-size: 9.5px; border-width: 1.5px; flex: 0 0 auto; }\n  .dz3-8 { margin-bottom: 5px; }\n  .dz3-9 { font-size: 10px; font-weight: 700; margin: 0 0 3px; line-height: 1.2; text-align: center; }\n  .dz3-10 { display: grid; grid-template-columns: repeat(6,1fr); gap: 3px; }\n  .dz3-11 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; margin-bottom: 0; }\n  .dz3-12 { font-size: 10px; font-weight: 700; margin: 0 0 3px; line-height: 1.2; }\n  .dz3-13 { display: grid; grid-template-columns: 1fr 1fr; gap: 3px; }\n  .dz3-14 { padding-top: 6px; margin-top: 6px; border-top: 1px solid var(--border-glass); text-align: center; }\n  .dz3-15 { font-size: 10px; color: var(--text-muted); letter-spacing: 0.3px; margin: 0 0 2px; line-height: 1.4; }\n.footer-badge {\n  padding: 3px 2px;\n  border-radius: 6px;\n  text-align: center;\n  font-size: 7px;\n  font-weight: 800;\n  line-height: 1.15;\n  text-transform: uppercase;\n  letter-spacing: 0.2px;\n  min-height: 0;\n  display: flex;\n  flex-direction: row; /* আইকন লেখার পাশে — ব্যাজের উচ্চতা অর্ধেক */\n  align-items: center;\n  justify-content: center;\n  gap: 3px;\n  color: var(--text-main);\n  background: var(--bg-surface-elevated);\n  border: 1px solid var(--border-glass);\n  box-shadow: none;\n  transition: transform 0.2s, box-shadow 0.2s;\n}\n.footer-badge:hover {\n  transform: translateY(-2px);\n  box-shadow: 0 4px 14px rgba(0,0,0,0.25); border-color: var(--secondary);\n}\n.footer-badge i { font-size: 8px; color: var(--gold); }\n.footer-badge-security { color: var(--text-main); }\n.footer-badge-security i { color: #6FB6E8; }\n.footer-badge-responsible { color: var(--text-main); }\n.footer-badge-responsible i { color: var(--secondary); }\n\n.footer-link {\n  color: var(--text-muted);\n  font-size: 11px;\n  font-weight: 600;\n  text-decoration: none;\n  padding: 1px 2px;\n  position: relative;\n  transition: color 0.2s;\n}\n.footer-link:hover, .footer-link:focus {\n  color: var(--secondary);\n}\n.footer-link:not(:last-child)::after {\n  content: \"\";\n  display: inline-block;\n  width: 3px;\n  height: 3px;\n  border-radius: 50%;\n  background: var(--border-glass, rgba(255,255,255,0.2));\n  margin-left: 10px;\n  vertical-align: middle;\n}\n.footer-copyright {\n  margin: 0;\n  font-size: 10px;\n  color: var(--text-muted);\n  letter-spacing: 0.2px;\n}\n\nbody.light-mode .footer-badge {\n  background: #FFFFFF;\n  border: 1px solid var(--border-glass);\n  color: var(--text-main);\n  box-shadow: 0 2px 8px rgba(0,0,0,0.06);\n}\nbody.light-mode .footer-badge i { color: var(--gold); }\nbody.light-mode .footer-badge-security { color: var(--text-main); }\nbody.light-mode .footer-badge-security i { color: #1e78c9; }\nbody.light-mode .footer-badge-responsible { color: var(--text-main); }\nbody.light-mode .footer-badge-responsible i { color: var(--secondary); }\nbody.light-mode .footer-link:hover, body.light-mode .footer-link:focus { color: var(--text-accent); }\n</style>\n\n<footer class=\"dz3-1\">\n  <div class=\"dz3-2\">\n\n    <!-- Brand and Links -->\n    <div class=\"dz3-3\">\n      <div class=\"dz3-logo-row\">\n        <div class=\"footer-18plus\" title=\"18+\">18+</div>\n        <a href=\"/\" class=\"brand-link dz3-4\" aria-label=\"";
            out += &esc(get(&l, "siteName"));
            out += "\"><picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--footer\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"";
            out += &esc(get(&l, "siteName"));
            out += "\" decoding=\"async\"></picture></a>\n        <div class=\"footer-license dz3-7\">Curacao Licensed</div>\n      </div>\n      <div class=\"dz3-5\">\n        <a href=\"/privacy\" class=\"footer-link\">";
            out += &esc(&json!(t("privacy_policy")));
            out += "</a>\n        <a href=\"/terms\" class=\"footer-link\">";
            out += &esc(&json!(t("terms_conditions")));
            out += "</a>\n        <a href=\"/rules\" class=\"footer-link\">";
            out += &esc(&json!(t("rules_regulation")));
            out += "</a>\n      </div>\n    </div>\n\n    ";
            out += "\n    ";
            if truthy(get(&l, "showHomeFeatures")) {
            out += "\n      ";
            out += &inc(root, &l, lang, stamp, "home-features", json!({}));
            out += "\n\n    <!-- লাইসেন্স সেকশন -->\n    <div class=\"dz3-8\">\n      <h3 class=\"text-main dz3-9\">";
            out += &esc(&json!(t("footer_license_title")));
            out += "</h3>\n      <div class=\"dz3-10\">\n        <div class=\"footer-badge\"><i class=\"fas fa-shield-alt\"></i>BMM</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-shield-alt\"></i>iTech Labs</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-certificate\"></i>GLI Certified</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-shield-alt\"></i>MGA</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-flask\"></i>Gaming Labs</div>\n        <div class=\"footer-badge\"><i class=\"fas fa-certificate\"></i>PAGCOR</div>\n      </div>\n    </div>\n\n    <div class=\"dz3-11\">\n      <!-- সুরক্ষা করা সেকশন -->\n      <div>\n        <h3 class=\"text-main dz3-12\">";
            out += &esc(&json!(t("footer_security_title")));
            out += "</h3>\n        <div class=\"dz3-13\">\n          <div class=\"footer-badge footer-badge-security\"><i class=\"fas fa-lock\"></i>iovation</div>\n          <div class=\"footer-badge footer-badge-security\"><i class=\"fas fa-user-shield\"></i>ThreatMetrix</div>\n        </div>\n      </div>\n\n      <!-- দায়িত্বশীলভাবে খেলুন সেকশন -->\n      <div>\n        <h3 class=\"text-main dz3-12\">";
            out += &esc(&json!(t("footer_responsible_gaming_title")));
            out += "</h3>\n        <div class=\"dz3-13\">\n          <div class=\"footer-badge footer-badge-responsible\"><i class=\"fas fa-heart\"></i>GamCare</div>\n          <div class=\"footer-badge footer-badge-responsible\"><i class=\"fas fa-hand-paper\"></i>BeGambleAware</div>\n        </div>\n      </div>\n    </div>\n    ";
            }
            out += "\n\n    <!-- Copyright -->\n    <div class=\"dz3-14\">\n      <p class=\"dz3-15\">\n        ";
            out += &esc(&json!(t("responsible_gaming_msg")));
            out += "\n      </p>\n      <p class=\"footer-copyright\">\n        ";
            out += &esc(&json!(t("footer_copyright")));
            out += "\n      </p>\n    </div>\n\n  </div>\n</footer>\n";
            out
        }
        _ => String::new(),
    }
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
/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    crate::partials::render(root, name, &merged(l, extra).to_string(), lang, stamp)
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
fn encode_uri(s: &str) -> String { s.bytes().map(|b| match b { b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'-'|b'_'|b'.'|b'~'|b'!'|b'*'|b'\''|b'('|b')' => (b as char).to_string(), _ => format!("%{b:02X}") }).collect() }
fn button(l: &Value) -> String {
    let variant = or(get(l, "btnVariant"), "secondary");
    let icon_only = !truthy(get(l, "btnLabel")) && truthy(get(l, "btnIcon"));
    let mut cls = vec!["ui-btn".to_string(), format!("ui-btn--{variant}")];
    if truthy(get(l, "btnSize")) { cls.push(format!("ui-btn--{}", text(get(l, "btnSize")))); }
    if icon_only { cls.push("ui-btn--icon".into()); }
    if truthy(get(l, "btnBlock")) { cls.push("ui-btn--block".into()); }
    if truthy(get(l, "btnClass")) { cls.push(text(get(l, "btnClass"))); }
    let mut attrs_obj = get(l, "btnAttrs").as_object().cloned().unwrap_or_default();
    let aria = if truthy(get(l, "btnAria")) { get(l, "btnAria").clone() }
        else if icon_only { get(l, "btnLabel").clone() } else { Value::Null };
    attrs_obj.insert("aria-label".into(), aria);
    let attrs = crate::admin_ui::call(&json!({"op":"attrs","args":[Value::Object(attrs_obj)]}));
    let attrs = attrs.as_str().unwrap_or("");
    let mut inner = String::new();
    if truthy(get(l, "btnIcon")) { inner += &format!("<i class=\"fas {}\" aria-hidden=\"true\"></i>", esc(get(l, "btnIcon"))); }
    if truthy(get(l, "btnLabel")) { inner += &format!("<span>{}</span>", esc(get(l, "btnLabel"))); }
    if truthy(get(l, "btnHref")) {
        format!("<a href=\"{}\" class=\"{}\"{}{}>{}</a>\n", esc(get(l, "btnHref")), esc(&json!(cls.join(" "))), attrs,
            if truthy(get(l,"btnDisabled")) { " aria-disabled=\"true\" tabindex=\"-1\"" } else { "" }, inner)
    } else {
        format!("<button type=\"{}\" class=\"{}\"{}{}>{}</button>\n", esc(&json!(or(get(l, "btnType"), "button"))), esc(&json!(cls.join(" "))), attrs,
            if truthy(get(l,"btnDisabled")) { " disabled" } else { "" }, inner)
    }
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
/// JS JSON.stringify-এর সংখ্যা: NaN/Infinity হলে null, পূর্ণ হলে দশমিক ছাড়া
fn js_num_value(n: f64) -> Value {
    if !n.is_finite() { Value::Null }
    else if n == n.trunc() && n.abs() < 9.007_199_254_740_992e15 { json!(n as i64) }
    else { json!(n) }
}
/// JS JSON.stringify
fn js_json(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()),
        Value::Array(a) => format!("[{}]", a.iter().map(js_json).collect::<Vec<_>>().join(",")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, x)| format!("{}:{}", js_json(&json!(k)), js_json(x))).collect::<Vec<_>>().join(",")),
    }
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
/// sms-health hFill: t(key)-তে {নাম} বসানো, পরপর
fn fill(t: &impl Fn(&str) -> String, key: &str, vars: &Value) -> String {
    let mut s = t(key);
    if let Some(o) = vars.as_object() {
        for (k, v) in o { s = js_replace(&s, &format!("{{{k}}}"), &string_of(Some(v))); }
    }
    s
}
/// cards walletLogo
fn wallet_logo(v: &Value) -> &'static str {
    let n = if truthy(v) { text(v).to_lowercase() } else { String::new() };
    for name in ["bkash", "nagad", "rocket", "upay"] {
        if n.contains(name) { return name; }
    }
    if n.contains("usdt") || n.contains("tether") { "usdt" } else { "" }
}
fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}
/// JS মানের ঘর পড়া (না থাকলে undefined-এর বদলে Null)
fn jget(v: Value, k: &str) -> Value { v.get(k).cloned().unwrap_or(Value::Null) }
fn jidx(v: Value, idx: &Value) -> Value {
    match &v {
        Value::Array(a) => {
            let i = js_num(Some(idx));
            if i >= 0.0 && i == i.trunc() { a.get(i as usize).cloned().unwrap_or(Value::Null) } else { Value::Null }
        }
        Value::Object(_) => v.get(&text(idx)).cloned().unwrap_or(Value::Null),
        Value::String(s) => {
            let i = js_num(Some(idx));
            if i >= 0.0 { json!(nb4_char_at(s, i as usize)) } else { Value::Null }
        }
        _ => Value::Null,
    }
}
fn jarr(v: Value) -> Vec<Value> { v.as_array().cloned().unwrap_or_default() }
fn jlen(v: &Value) -> usize {
    match v {
        Value::Array(a) => a.len(),
        Value::String(s) => utf16_len(s),
        Value::Object(o) => o.len(),
        _ => 0,
    }
}
/// JS a + b: লেখা থাকলে জোড়া, নইলে যোগ
fn jadd(a: Value, b: Value) -> Value {
    if a.is_string() || b.is_string() || a.is_array() || b.is_array() || a.is_object() || b.is_object() {
        json!(format!("{}{}", string_of(Some(&a)), string_of(Some(&b))))
    } else {
        json!(js_num_value(js_num(Some(&a)) + js_num(Some(&b))))
    }
}
fn jcmp(a: &Value, b: &Value, op: &str) -> bool {
    if let (Value::String(x), Value::String(y)) = (a, b) {
        return match op { ">" => x > y, "<" => x < y, ">=" => x >= y, _ => x <= y };
    }
    let (x, y) = (js_num(Some(a)), js_num(Some(b)));
    match op { ">" => x > y, "<" => x < y, ">=" => x >= y, _ => x <= y }
}
fn jtypeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object", Value::Bool(_) => "boolean",
        Value::Number(_) => "number", Value::String(_) => "string", _ => "object",
    }
}
fn nb4_char_at(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    units.get(n).map(|u| String::from_utf16_lossy(&[*u])).unwrap_or_default()
}
fn nb4_math_max(vals: &[f64]) -> f64 {
    if vals.iter().any(|v| v.is_nan()) { f64::NAN } else { vals.iter().copied().fold(f64::NEG_INFINITY, f64::max) }
}
fn nb4_math_min(vals: &[f64]) -> f64 {
    if vals.iter().any(|v| v.is_nan()) { f64::NAN } else { vals.iter().copied().fold(f64::INFINITY, f64::min) }
}
/// rewards: শিরোনামের আগের ইমোজি/ফাঁকা সরানো
fn nb4_strip_lead(s: &str) -> String {
    s.trim_start_matches(|c: char| c.is_whitespace()
        || ('\u{2600}'..='\u{27bf}').contains(&c) || c == '\u{fe0f}'
        || ('\u{1f300}'..='\u{1faff}').contains(&c)).to_string()
}
fn nb4_strip_trail(s: &str) -> String {
    s.trim_end().trim_end_matches(['\u{203a}', '>']).trim_end().to_string()
}
/// rewards rwSum(keys): rb-র ঘরগুলোর যোগ
fn nb4_rw_sum(rb: &Value, keys: &Value) -> f64 {
    jarr(keys.clone()).iter().map(|k| {
        let n = js_num(Some(&jget(rb.clone(), &text(k))));
        if n.is_nan() { 0.0 } else { n }
    }).sum()
}
/// JS লেখার দৈর্ঘ্য (UTF-16 একক)
fn utf16_len(s: &str) -> usize { s.encode_utf16().count() }
fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}
fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }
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
fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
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

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { crate::partials::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }
    #[test]
    fn parity_night4_user() {
        let out = r("games-lobby", json!({"cspNonce":"n","selected":{"q":"","category":"all"},"categories":["slots"],"games":[{"name":"G<x>","provider":"p 1","provider_game_id":"g/2","thumbnail_url":"","fallback_art":"/f.png","suspended":false}],"hasMore":true,"page":1}));
        assert!(out.contains("G&lt;x&gt;") && out.contains("/games/launch/p%201/g%2F2") && out.contains("lobbyMore") && out.contains("noimg"), "{out}");
        let out = r("matches", json!({"cspNonce":"n","sport":"all","currentPage":"matches","user":{"id":1}}));
        assert!(out.contains("matchesConfig") && out.contains("\"loggedIn\":true") && out.contains("accumulator_bet"), "{out}");
        let out = r("notifications", json!({"cspNonce":"n","notifications":[{"title":"T<x>","message":"M","type":"success","is_read":false,"created_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("T&lt;x&gt;") && out.contains("✅") && out.contains("&#34;title&#34;"), "{out}");
        let out = r("profile-badges", json!({"cspNonce":"n","csrfToken":"c","badges":[{"code":"first","name":"N<x>","desc":"D","icon":"🏆","earned":true,"claimable":true,"reward":50},{"code":"next","name":"N2","desc":"D2","icon":"🔒","earned":false,"claimable":false,"reward":100}]}));
        assert!(out.contains("1 / 2") && out.contains("N&lt;x&gt;") && out.contains("/profile/badges/first/claim"), "{out}");
        let out = r("profile-cards", json!({"cspNonce":"n","cards":[{"id":1,"bank_name":"bKash<x>","account_number":"01"}],"cryptoCards":[{"id":2,"bank_name":"USDT","account_number":"addr"}]}));
        assert!(out.contains("/images/bkash.png") && out.contains("bKash&lt;x&gt;") && out.contains("/images/usdt.png"), "{out}");
        let out = r("profile-contest", json!({"cspNonce":"n","contest":{"monthName":"Jan","prizes":[{"rank":1,"prize":1000}],"leaders":[{"rank":1,"username":"u<x>","referrals":5,"isMe":true}],"myRank":{"referrals":5}},"pastContests":[{"monthName":"Dec","leaders":[{"rank":2,"username":"v","referrals":3,"prize":100,"isMe":false}]}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("🥇") && out.contains("🥈"), "{out}");
        let out = r("profile-periodic", json!({"cspNonce":"n","weekly":{"netLoss":1000,"amount":100,"claimed":false,"available":true},"monthly":{"turnover":5000,"bonus":200,"claimed":false,"available":true,"tiers":[{"min":1000,"bonus":50}]}}));
        assert!(out.contains("১,০০০") && out.contains("per_weekly_claim") && out.contains("per_monthly_claim"), "{out}");
        let out = r("profile-rewards", json!({"cspNonce":"n","reward":{"turnover":500,"nextTier":{"min_turnover":1000,"bonus_amount":100},"currentTier":{"bonus_amount":50},"claimed":false,"tiers":[{"min_turnover":100,"bonus_amount":10}]},"user":{"username":"u<x>","coins":1500,"avatar":""},"vip":{"level":2,"progress":500,"totalTurnover":1234.7,"next":{"min_turnover":2000}},"rewardBadges":{"items":{"luckyWheel":1,"vipCard":2}},"badgesPreview":{"earnedCount":1,"totalCount":3,"earned":[{"name":"B<x>","icon":"🏆","code":"x","desc":"d"}]},"referralSummary":{"totalInvites":3,"totalCommission":250}}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("data-target=\"50\"") && out.contains("rw-ach-data") && out.contains("B&lt;x&gt;"), "{out}");
        let out = r("profile-vip", json!({"cspNonce":"n","cards":[],"vip":{"level":2,"current":{"name":"Gold<x>"},"progress":50,"totalTurnover":1500,"toNext":500,"next":{"name":"Plat"},"levels":[{"level":1,"name":"Silver","min_turnover":0,"upgrade_bonus":0},{"level":2,"name":"Gold","min_turnover":1000,"upgrade_bonus":100}]}}));
        assert!(out.contains("Gold&lt;x&gt;") && out.contains("data-progress=\"50\"") && out.contains("Plat"), "{out}");
        for p in ["games/lobby", "matches", "notifications", "profile/badges", "profile/cards", "profile/contest", "profile/periodic", "profile/rewards", "profile/vip"] {
            assert!(crate::partials::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
        let out = r("partials-floating-promo", json!({"cspNonce":"n","assetVersion":"1"}));
        assert!(out.contains("lpPromo") && out.contains("offer-1-bn.webp") && out.contains("partials-floating-promo.js?v=1"), "{out}");
        assert_eq!(r("partials-floating-promo", json!({"isAgentUser":true,"cspNonce":"n"})), "");
        let out = r("partials-footer", json!({"cspNonce":"n","siteName":"Bet420"}));
        assert!(out.contains("footer-copyright") && !out.contains("home-features"), "{out}");
        for p in ["partials/floating-promo", "partials/footer"] {
            assert!(crate::partials::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }

    }
}

}

pub(crate) mod night5_auth {
//! views_auth পেজ — native Rust rendering (আগে views/*.ejs ছিল)। partials::render থেকে ডাকা হয়।
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
#[allow(unused_variables)]
pub(crate) fn page(root: &Path, name: &str, l: &Value, locals_json: &str, lang: &str, stamp: &str,
                     table: &Value, t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> Option<String> {
    let l = l.clone();
    Some(match name {
        "login" => {

            let mut out = String::new();
            out += &(render(root, "head", locals_json, lang, stamp));
            out += "\n<div class=\"auth-page\">\n  <div class=\"auth-shell\">\n\n    <div class=\"auth-brand\">\n      <a href=\"/\" class=\"brand-link\" aria-label=\"";
            out += &(esc(get(&l, "siteName")));
            out += "\"><picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--auth\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"";
            out += &(esc(get(&l, "siteName")));
            out += "\" decoding=\"async\"></picture></a>\n    </div>\n\n    <div class=\"auth-card\">\n      <h1 class=\"auth-title\">";
            out += &(esc(table.get("login_title").unwrap_or(&Value::Null)));
            out += "</h1>\n      <p class=\"auth-subtitle\">";
            out += &(esc(table.get("login_subtitle").unwrap_or(&Value::Null)));
            out += "</p>\n\n      <form action=\"/login\" method=\"POST\" id=\"loginForm\" novalidate>\n        <input type=\"hidden\" name=\"form_rendered_at\" value=\"";
            out += &(esc(get(&l, "formRenderedAt")));
            out += "\">\n\n        <!-- হানিপট — বট ডিটেকশন (ব্যাকএন্ড এই ফিল্ড চেক করে), পরিবর্তন করা হয়নি -->\n        <div class=\"auth-honeypot\" aria-hidden=\"true\">\n          <label for=\"website\">Website</label>\n          <input type=\"text\" id=\"website\" name=\"website\" tabindex=\"-1\" autocomplete=\"off\">\n        </div>\n\n        <div class=\"auth-field\">\n          <label class=\"auth-label\" for=\"identifier\">";
            out += &(esc(table.get("email_or_phone").unwrap_or(&Value::Null)));
            out += "</label>\n          <div class=\"auth-input-wrap\">\n            <input\n              type=\"text\"\n              id=\"identifier\"\n              name=\"identifier\"\n              class=\"auth-input\"\n              placeholder=\"";
            out += &(esc(table.get("email_or_phone_placeholder").unwrap_or(&Value::Null)));
            out += "\"\n              autocomplete=\"username\"\n              autocapitalize=\"none\"\n              spellcheck=\"false\"\n              aria-describedby=\"identifierError\"\n              required>\n          </div>\n          <span class=\"auth-error\" id=\"identifierError\" role=\"alert\"></span>\n        </div>\n\n        <div class=\"auth-field\">\n          <label class=\"auth-label\" for=\"password\">";
            out += &(esc(table.get("password").unwrap_or(&Value::Null)));
            out += "</label>\n          <div class=\"auth-input-wrap\">\n            <input\n              type=\"password\"\n              id=\"password\"\n              name=\"password\"\n              class=\"auth-input auth-input--password\"\n              placeholder=\"";
            out += &(esc(table.get("password_placeholder").unwrap_or(&Value::Null)));
            out += "\"\n              autocomplete=\"current-password\"\n              aria-describedby=\"passwordError\"\n              required>\n            <button\n              type=\"button\"\n              class=\"auth-eye\"\n              data-toggle-password=\"password\"\n              aria-label=\"";
            out += &(esc(table.get("show_password").unwrap_or(&Value::Null)));
            out += "\"\n              data-label-show=\"";
            out += &(esc(table.get("show_password").unwrap_or(&Value::Null)));
            out += "\"\n              data-label-hide=\"";
            out += &(esc(table.get("hide_password").unwrap_or(&Value::Null)));
            out += "\">\n              <span aria-hidden=\"true\">👁️</span>\n            </button>\n          </div>\n          <span class=\"auth-error\" id=\"passwordError\" role=\"alert\"></span>\n        </div>\n\n        <a href=\"/forgot-password\" class=\"auth-forgot\">";
            out += &(esc(table.get("forgot_password_q").unwrap_or(&Value::Null)));
            out += "</a>\n\n        ";
            out += &(inc(root, &l, lang, stamp, "captcha-field", json!({"captcha": get(&l, "captcha")})));
            out += "\n\n        <button type=\"submit\" id=\"loginSubmitBtn\" class=\"auth-submit\">";
            out += &(esc(table.get("login").unwrap_or(&Value::Null)));
            out += "</button>\n\n        ";
            if !truthy(get(&l, "inApp")) {
            out += "\n        <div class=\"auth-divider\">";
            out += &(esc(table.get("or_divider").unwrap_or(&Value::Null)));
            out += "</div>\n\n        <a href=\"/auth/google\" class=\"auth-google-btn\">\n          <svg viewBox=\"0 0 48 48\" aria-hidden=\"true\">\n            <path fill=\"#FFC107\" d=\"M43.611,20.083H42V20H24v8h11.303c-1.649,4.657-6.08,8-11.303,8c-6.627,0-12-5.373-12-12s5.373-12,12-12c3.059,0,5.842,1.154,7.961,3.039l5.657-5.657C34.046,6.053,29.268,4,24,4C12.955,4,4,12.955,4,24s8.955,20,20,20s20-8.955,20-20C44,22.659,43.862,21.35,43.611,20.083z\"/>\n            <path fill=\"#FF3D00\" d=\"M6.306,14.691l6.571,4.819C14.655,15.108,18.961,12,24,12c3.059,0,5.842,1.154,7.961,3.039l5.657-5.657C34.046,6.053,29.268,4,24,4C16.318,4,9.656,8.337,6.306,14.691z\"/>\n            <path fill=\"#4CAF50\" d=\"M24,44c5.166,0,9.86-1.977,13.409-5.192l-6.19-5.238C29.211,35.091,26.715,36,24,36c-5.202,0-9.619-3.317-11.283-7.946l-6.522,5.025C9.505,39.556,16.227,44,24,44z\"/>\n            <path fill=\"#1976D2\" d=\"M43.611,20.083H42V20H24v8h11.303c-0.792,2.237-2.231,4.166-4.087,5.571c0.001-0.001,0.002-0.001,0.003-0.002l6.19,5.238C36.971,39.205,44,34,44,24C44,22.659,43.862,21.35,43.611,20.083z\"/>\n          </svg>\n          ";
            out += &(esc(table.get("continue_with_google").unwrap_or(&Value::Null)));
            out += "\n        </a>\n        ";
            }
            out += "\n      </form>\n\n      <p class=\"auth-alt\">\n        ";
            out += &(esc(table.get("no_account").unwrap_or(&Value::Null)));
            out += " <a href=\"/register\">";
            out += &(esc(table.get("register_now").unwrap_or(&Value::Null)));
            out += "</a>\n      </p>\n    </div>\n\n    <p class=\"auth-back\">\n      <a href=\"/\">";
            out += &(esc(table.get("back_to_home").unwrap_or(&Value::Null)));
            out += "</a>\n    </p>\n\n  </div>\n</div>\n\n<script type=\"application/json\" id=\"loginConfig\">";
            out += &(json_safe(json!({"errIdentifier": table.get("error_identifier_required").cloned().unwrap_or(Value::Null), "errPassword": table.get("error_password_required").cloned().unwrap_or(Value::Null), "signingIn": table.get("signing_in").cloned().unwrap_or(Value::Null)})));
            out += "</script>\n<script src=\"/js/views/login.js\"></script>\n";
            out
        }
        _ => return None,
    })
}

}

pub(crate) mod night5_profile {
//! views_profile পেজ — native Rust rendering (আগে views/*.ejs ছিল)। partials::render থেকে ডাকা হয়।
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
#[allow(unused_variables)]
pub(crate) fn page(root: &Path, name: &str, l: &Value, locals_json: &str, lang: &str, stamp: &str,
                     table: &Value, t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> Option<String> {
    let l = l.clone();
    Some(match name {
        "profile-support" => {

            let mut out = String::new();
            out += &(render(root, "head", locals_json, lang, stamp));
            out += "\n\n<div class=\"container sh-wrap\">\n  ";
            out += &(render(root, "flash", locals_json, lang, stamp));
            out += "\n\n  <div class=\"sh-topbar\">\n    <a href=\"/profile\" data-back class=\"sh-back\"><i class=\"fas fa-arrow-left\"></i></a>\n    <span class=\"sh-title\">";
            out += &(esc(table.get("support_center").unwrap_or(&Value::Null)));
            out += "</span>\n    <span class=\"im79-1\"></span>\n  </div>\n\n  <div class=\"sh-card\">\n    <div class=\"sh-link-list\">\n      <a href=\"/chat\" class=\"sh-link-item\">\n        <span class=\"sh-link-icon\"><i class=\"fas fa-headset\"></i></span>\n        <span class=\"sh-link-mid\"><span class=\"sh-link-title\">";
            out += &(esc(table.get("customer_service").unwrap_or(&Value::Null)));
            out += "</span><span class=\"sh-link-sub\">";
            out += &(esc(table.get("live_chat_support").unwrap_or(&Value::Null)));
            out += "</span></span>\n        <i class=\"fas fa-chevron-right sh-chev\"></i>\n      </a>\n      <a href=\"/chat\" class=\"sh-link-item\">\n        <span class=\"sh-link-icon\"><i class=\"fas fa-circle-question\"></i></span>\n        <span class=\"sh-link-mid\"><span class=\"sh-link-title\">";
            out += &(esc(table.get("help_center").unwrap_or(&Value::Null)));
            out += "</span><span class=\"sh-link-sub\">";
            out += &(esc(table.get("help_and_guides").unwrap_or(&Value::Null)));
            out += "</span></span>\n        <i class=\"fas fa-chevron-right sh-chev\"></i>\n      </a>\n      <a href=\"/notifications\" class=\"sh-link-item\">\n        <span class=\"sh-link-icon\"><i class=\"fas fa-envelope\"></i></span>\n        <span class=\"sh-link-mid\"><span class=\"sh-link-title\">";
            out += &(esc(table.get("internal_messages").unwrap_or(&Value::Null)));
            out += "</span><span class=\"sh-link-sub\">";
            out += &(esc(table.get("your_notifications_messages").unwrap_or(&Value::Null)));
            out += "</span></span>\n        <i class=\"fas fa-chevron-right sh-chev\"></i>\n      </a>\n      <a href=\"/profile/feedback\" class=\"sh-link-item\">\n        <span class=\"sh-link-icon\"><i class=\"fas fa-comment-dots\"></i></span>\n        <span class=\"sh-link-mid\"><span class=\"sh-link-title\">";
            out += &(esc(table.get("suggestions").unwrap_or(&Value::Null)));
            out += "</span><span class=\"sh-link-sub\">";
            out += &(esc(table.get("give_feedback").unwrap_or(&Value::Null)));
            out += "</span></span>\n        <i class=\"fas fa-chevron-right sh-chev\"></i>\n      </a>\n    </div>\n  </div>\n\n  <div class=\"sh-card\">\n    <div class=\"sh-card-title\"><i class=\"fas fa-circle-info dz78-1\"></i> ";
            out += &(esc(table.get("faq_title").unwrap_or(&Value::Null)));
            out += "</div>\n    <details class=\"sh-faq\"><summary>";
            out += &(esc(table.get("faq_deposit_time_q").unwrap_or(&Value::Null)));
            out += "</summary><div class=\"sh-faq-body\">";
            out += &(esc(table.get("faq_deposit_time_a").unwrap_or(&Value::Null)));
            out += "</div></details>\n    <details class=\"sh-faq\"><summary>";
            out += &(esc(table.get("faq_withdraw_req_q").unwrap_or(&Value::Null)));
            out += "</summary><div class=\"sh-faq-body\">";
            out += &(esc(table.get("faq_withdraw_req_a").unwrap_or(&Value::Null)));
            out += "</div></details>\n  </div>\n</div>\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz78-1 { color: var(--text-accent); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im79-1 { width: 40px; }\n.sh-wrap { padding: 15px; padding-bottom: 100px; }\n.sh-topbar { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }\n.sh-back { color: var(--text-main); text-decoration: none; width: 40px; height: 40px; background: rgba(255,255,255,0.05); border-radius: 50%; display: flex; align-items: center; justify-content: center; }\n.sh-title { color: var(--text-main); font-size: 17px; font-weight: 800; }\n.sh-card { background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 18px; padding: 12px 16px; margin-bottom: 14px; box-shadow: 0 6px 20px rgba(0,0,0,0.18); }\n.sh-card-title { color: var(--text-main); font-size: 14.5px; font-weight: 800; display: flex; align-items: center; gap: 8px; padding: 6px 2px 12px; }\n.sh-link-list { display: flex; flex-direction: column; }\n.sh-link-item { display: flex; align-items: center; gap: 12px; padding: 13px 4px; text-decoration: none; border-bottom: 1px solid var(--border-glass); }\n.sh-link-item:last-child { border-bottom: none; }\n.sh-link-icon { width: 38px; height: 38px; border-radius: 50%; background: rgba(245,158,11,0.12); color: var(--text-accent); display: flex; align-items: center; justify-content: center; font-size: 15px; flex-shrink: 0; }\n.sh-link-mid { flex: 1; display: flex; flex-direction: column; gap: 2px; }\n.sh-link-title { font-size: 13.5px; font-weight: 700; color: var(--text-main); }\n.sh-link-sub { font-size: 11px; color: var(--text-muted); }\n.sh-chev { font-size: 11px; color: var(--text-muted); }\n.sh-faq { border-bottom: 1px solid var(--border-glass); padding: 10px 2px; }\n.sh-faq:last-child { border-bottom: none; }\n.sh-faq summary { list-style: none; cursor: pointer; font-size: 13px; font-weight: 700; color: var(--text-main); }\n.sh-faq summary::-webkit-details-marker { display: none; }\n.sh-faq-body { font-size: 12.5px; color: var(--text-muted); margin-top: 8px; line-height: 1.6; }\nbody.light-mode .sh-card { background: #ffffff; border-color: rgba(0,0,0,0.05); }\nbody.light-mode .sh-link-title, body.light-mode .sh-card-title { color: #374151; }\n</style>\n\n";
            out += &(render(root, "navbar", locals_json, lang, stamp));
            out += "\n";
            out += &(render(root, "bottom-nav", locals_json, lang, stamp));
            out += "\n";
            out
        }
        "profile-referral" => {

            let en = get(&l, "lang").as_str() == Some("en");
            let fmt_n = |v: Option<&Value>| locale_num(Some(&json!(js_num(v))), en);
            let stats = get(&l, "stats");
            let funnel = get(&l, "funnel");
            let ns = get(stats, "nextStep");
            let prog = get(stats, "program");
            let share = get(&l, "share");
            let ref_link = if truthy(share) { get(share, "link").clone() } else { Value::Null };
            let mut out = String::new();
            out += &(render(root, "head", locals_json, lang, stamp));
            out += "\n<link rel=\"stylesheet\" href=\"/css/reward-pages.css\">\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz76-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz76-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz76-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz76-4 { background: linear-gradient(135deg,#10b981,#06b6d4); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz76-5 { color: var(--text-main); font-size: 16px; font-weight: bold; margin-bottom: 4px; }\n  .dz76-6 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz76-7 { background: rgba(255,255,255,0.05); border-radius: 12px; padding: 14px; text-align: center; }\n  .dz76-8 { color: #f59e0b; font-size: 22px; font-weight: bold; }\n  .dz76-9 { color: var(--text-muted); font-size: 11px; margin-top: 4px; }\n  .dz76-10 { color: #10b981; font-size: 22px; font-weight: bold; }\n  .dz76-11 { color: var(--text-accent); font-size: 22px; font-weight: bold; }\n  .dz76-12 { background: rgba(245,158,11,0.1); border: 1px solid #f59e0b; border-radius: 12px; padding: 14px; margin-bottom: 16px; text-align: center; }\n  .dz76-13 { color: var(--text-main); font-size: 13px; }\n  .dz76-14 { color: #f59e0b; font-size: 24px; font-weight: bold; margin-top: 4px; }\n  .dz76-15 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; margin-bottom: 14px; }\n  .dz76-16 { color: var(--text-muted); font-size: 13px; margin-bottom: 8px; }\n  .dz76-17 { flex: 1; background: rgba(255,255,255,0.1); border-radius: 8px; padding: 12px; color: #f59e0b; font-size: 18px; font-weight: bold; letter-spacing: 2px; text-align: center; }\n  .dz76-18 { background: var(--grad-primary); color: #fff; border: none; border-radius: 8px; padding: 12px 16px; cursor: pointer; }\n  .dz76-19 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; margin-bottom: 16px; }\n  .dz76-20 { flex: 1; background: rgba(255,255,255,0.1); border-radius: 8px; padding: 10px; color: var(--text-main); font-size: 12px; word-break: break-all; }\n  .dz76-21 { background: #10b981; color: #fff; border: none; border-radius: 8px; padding: 12px 16px; cursor: pointer; }\n  .dz76-22 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz76-23 { display: flex; justify-content: space-between; align-items: center; padding: 10px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz76-24 { color: var(--text-muted); font-size: 10px; }\n  .dz76-25 { color: #10b981; font-size: 11px; }\n  .dz76-26 { color: #f59e0b; font-size: 11px; }\n  .dz76-27 { color: var(--text-muted); font-size: 11px; }\n  .dz76-28 { color: var(--text-muted); font-size: 13px; text-align: center; padding: 10px; }\n  .dz76-29 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; }\n  .dz76-30 { display: flex; justify-content: space-between; align-items: center; padding: 8px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz76-31 { color: var(--text-main); font-size: 12px; }\n  .dz76-32 { color: #10b981; font-size: 14px; font-weight: bold; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im77-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im77-2 { font-size: 40px; margin-bottom: 8px; }\n  .im77-3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 10px; margin-bottom: 16px; }\n  .im77-4 { display: flex; gap: 8px; align-items: center; }\n  .rf1-grid4 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-bottom: 16px; }\n  .rf1-share { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 12px; }\n  .rf1-sbtn { display: block; text-align: center; background: rgba(255,255,255,0.1); color: var(--text-main); border-radius: 8px; padding: 10px; font-size: 13px; text-decoration: none; }\n</style>\n\n";
            out += &(render(root, "navbar", locals_json, lang, stamp));
            out += "\n";
            out += "\n<div class=\"container dz76-1\">\n  ";
            out += &(render(root, "flash", locals_json, lang, stamp));
            out += "\n\n  <div class=\"im77-1\">\n    <a class=\"dz76-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz76-3\">";
            out += &(esc(table.get("invite_friends_title").unwrap_or(&Value::Null)));
            out += "</h1>\n  </div>\n\n  <!-- আয়ের লক্ষ্য -->\n  <div class=\"eg-goal\">\n    <div class=\"im77-2\">🏆</div>\n    <h3>";
            out += &(te("eg_title"));
            out += "</h3>\n    <div class=\"eg-amt\">৳ ";
            out += &(esc(&json!(fmt_n(stats.get("totalEarnings")))));
            out += "</div>\n    <div class=\"dz76-5\">";
            out += &(esc(table.get("refer_and_earn").unwrap_or(&Value::Null)));
            out += "</div>\n    <div class=\"dz76-6\">";
            out += &(te("ref_tagline"));
            out += "</div>\n  </div>\n\n  <!-- ফানেল: ক্লিক → সাইন-আপ → ডিপোজিট -->\n  <div class=\"im77-3\" id=\"ref-funnel\">\n    <div class=\"dz76-7\">\n      <div class=\"dz76-8\" id=\"ref-funnel-clicks\">";
            out += &(esc(&json!(fmt_n(funnel.get("clicks")))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(te("ref_funnel_clicks"));
            out += "</div>\n    </div>\n    <div class=\"dz76-7\">\n      <div class=\"dz76-10\" id=\"ref-funnel-signups\">";
            out += &(esc(&json!(fmt_n(funnel.get("signups")))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(te("ref_funnel_signups"));
            out += "</div>\n    </div>\n    <div class=\"dz76-7\">\n      <div class=\"dz76-11\" id=\"ref-funnel-deposits\">";
            out += &(esc(&json!(fmt_n(funnel.get("deposits")))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(te("ref_funnel_deposits"));
            out += "</div>\n    </div>\n  </div>\n\n  <!-- পরিসংখ্যান -->\n  <div class=\"rf1-grid4\">\n    <div class=\"dz76-7 eg-tile eg-a\">\n      <div class=\"dz76-8\" id=\"ref-total\">";
            out += &(esc(&json!(fmt_n(stats.get("totalReferrals")))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(esc(table.get("total_referrals").unwrap_or(&Value::Null)));
            out += "</div>\n    </div>\n    <div class=\"dz76-7 eg-tile eg-b\">\n      <div class=\"dz76-10\" id=\"ref-success\">";
            out += &(esc(&json!(fmt_n(stats.get("successfulReferrals")))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(esc(table.get("successful_referrals").unwrap_or(&Value::Null)));
            out += "</div>\n    </div>\n    <div class=\"dz76-7 eg-tile eg-c\">\n      <div class=\"dz76-8\" id=\"ref-pending\">";
            out += &(esc(&json!(fmt_n(Some(&json!(if truthy(get(stats, "pendingReferrals")) { js_num(stats.get("pendingReferrals")) } else { 0.0 }))))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(te("ref_pending_label"));
            out += "</div>\n    </div>\n    <div class=\"dz76-7 eg-tile eg-d\">\n      <div class=\"dz76-11\" id=\"ref-earnings\">";
            out += &(esc(&json!(fmt_n(stats.get("totalEarnings")))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(esc(table.get("total_earnings").unwrap_or(&Value::Null)));
            out += "</div>\n    </div>\n  </div>\n\n  <!-- পরের ধাপ -->\n  ";
            if truthy(ns) {
            out += "\n  <div class=\"dz76-12\" id=\"ref-next-step\" data-state=\"";
            out += &(esc(get(ns, "state")));
            out += "\">\n    <div class=\"dz76-13\">";
            out += &(te("ref_next_title"));
            out += "</div>\n    <div class=\"dz76-9\">\n      ";
            if get(ns, "state").as_str() == Some("max") {
            out += "\n        ";
            out += &(esc(&json!(js_replace(&t("ref_next_max"), "{bonus}", &fmt_n(ns.get("bonus"))))));
            out += "\n      ";
            } else if get(ns, "state").as_str() == Some("up") {
            out += "\n        ";
            out += &(esc(&json!(js_replace(&js_replace(&t("ref_next_up"), "{need}", &fmt_n(ns.get("needDeposit"))), "{bonus}", &fmt_n(ns.get("bonus"))))));
            out += "\n      ";
            } else {
            out += "\n        ";
            out += &(esc(&json!(js_replace(&js_replace(&t("ref_next_first"), "{need}", &fmt_n(ns.get("needDeposit"))), "{bonus}", &fmt_n(ns.get("bonus"))))));
            out += "\n      ";
            }
            out += "\n    </div>\n  </div>\n  ";
            }
            out += "\n\n  ";
            out += "\n  ";
            out += "\n  <div class=\"dz76-12\" id=\"ref-program\">\n    ";
            if truthy(prog) && get(prog, "mode").as_str() == Some("slab") {
            out += "\n      <div class=\"dz76-13\">";
            out += &(te("ref_slab_title"));
            out += "</div>\n      ";
            for sl in get(prog, "slabs").as_array().cloned().unwrap_or_default() { let sl = &sl;
            out += "\n        <div class=\"dz76-23\">\n          <div class=\"dz76-9\">";
            out += &(esc(&json!(if matches!(sl.get("max"), Some(Value::Null)) { js_replace(&t("ref_slab_plus"), "{from}", &fmt_n(sl.get("min"))) } else { js_replace(&js_replace(&t("ref_slab_range"), "{from}", &fmt_n(sl.get("min"))), "{to}", &fmt_n(sl.get("max"))) })));
            out += "</div>\n          <div class=\"dz76-14\">";
            out += &(esc(&json!(fmt_n(sl.get("amount")))));
            out += " ";
            out += &(te("ref_taka"));
            out += "</div>\n        </div>\n      ";
            }
            out += "\n      <div class=\"dz76-9\">";
            out += &(esc(&json!(js_replace(&t("ref_condition_min"), "{min}", &fmt_n(prog.get("minDeposit"))))));
            out += "</div>\n      <div class=\"dz76-9\">";
            out += &(esc(&json!(js_replace(&js_replace(&t("ref_turnover_note"), "{s}", &fmt_n(get(prog, "turnover").get("sports"))), "{c}", &fmt_n(get(prog, "turnover").get("casino"))))));
            out += "</div>\n    ";
            } else {
            out += "\n      <div class=\"dz76-13\">";
            out += &(esc(table.get("next_referral_reward").unwrap_or(&Value::Null)));
            out += "</div>\n      <div class=\"dz76-14\">";
            out += &(esc(&json!(match stats.get("nextBonus") { None | Some(Value::Null) => String::new(), v => format!("{} {}", fmt_n(v), t("ref_taka")) })));
            out += "</div>\n      ";
            if truthy(prog) {
            out += "\n        <div class=\"dz76-9\">";
            out += &(esc(&json!(js_replace(&t("ref_condition_min"), "{min}", &fmt_n(prog.get("minDeposit"))))));
            out += "</div>\n        <div class=\"dz76-9\">";
            out += &(esc(&json!(js_replace(&js_replace(&t("ref_turnover_note"), "{s}", &fmt_n(get(prog, "turnover").get("sports"))), "{c}", &fmt_n(get(prog, "turnover").get("casino"))))));
            out += "</div>\n      ";
            }
            out += "\n    ";
            }
            out += "\n    <div class=\"dz76-9\">";
            out += &(te("ref_first_deposit_info"));
            out += "</div>\n  </div>\n\n  <!-- রেফারেল লিংক -->\n  <div class=\"dz76-19\">\n    <div class=\"dz76-16\">";
            out += &(esc(table.get("your_referral_link").unwrap_or(&Value::Null)));
            out += "</div>\n    <div class=\"im77-4\">\n      <div class=\"dz76-20\" id=\"ref-link\">";
            out += &(esc(&json!(or(&ref_link, "N/A"))));
            out += "</div>\n      <button class=\"dz76-18\" data-referral-action=\"copy\">";
            out += &(esc(table.get("copy_short").unwrap_or(&Value::Null)));
            out += "</button>\n    </div>\n    ";
            if truthy(share) {
            out += "\n    <div class=\"dz76-9\">";
            out += &(te("ref_share_via"));
            out += "</div>\n    <div class=\"rf1-share\">\n      <a class=\"rf1-sbtn\" id=\"ref-share-whatsapp\" href=\"";
            out += &(esc(get(share, "whatsapp")));
            out += "\" target=\"_blank\" rel=\"noopener noreferrer\">WhatsApp</a>\n      <a class=\"rf1-sbtn\" id=\"ref-share-telegram\" href=\"";
            out += &(esc(get(share, "telegram")));
            out += "\" target=\"_blank\" rel=\"noopener noreferrer\">Telegram</a>\n      <a class=\"rf1-sbtn\" id=\"ref-share-facebook\" href=\"";
            out += &(esc(get(share, "facebook")));
            out += "\" target=\"_blank\" rel=\"noopener noreferrer\">Facebook</a>\n      <a class=\"rf1-sbtn\" id=\"ref-share-messenger\" href=\"";
            out += &(esc(get(share, "messenger")));
            out += "\" rel=\"noopener noreferrer\">Messenger</a>\n    </div>\n    <button class=\"dz76-21\" data-referral-action=\"share\">";
            out += &(esc(table.get("share").unwrap_or(&Value::Null)));
            out += "</button>\n    ";
            }
            out += "\n  </div>\n\n  <!-- আমার টিম -->\n  <div class=\"dz76-19\">\n    <div class=\"dz76-22\">";
            out += &(esc(table.get("my_team").unwrap_or(&Value::Null)));
            out += "</div>\n    ";
            if get(stats, "team").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n      ";
            for member in get(stats, "team").as_array().cloned().unwrap_or_default() { let member = &member;
            out += "\n        <div class=\"dz76-23\">\n          <div>\n            <div class=\"dz76-13\">";
            out += &(esc(get(member, "username")));
            out += "</div>\n            <div class=\"dz76-24\">";
            out += &(esc(&json!(locale_day(member.get("created_at"), en))));
            out += "</div>\n          </div>\n          <div>\n            ";
            if truthy(get(member, "signup_bonus_paid")) && !truthy(get(member, "bonus_held")) {
            out += "\n              <span class=\"dz76-25\">";
            out += &(te("ref_status_bonus_received"));
            out += "</span>\n            ";
            } else {
            out += "\n              <span class=\"dz76-27\">";
            out += &(te("ref_status_pending"));
            out += "</span>\n            ";
            }
            out += "\n          </div>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"dz76-28\">";
            out += &(esc(table.get("no_referrals_yet").unwrap_or(&Value::Null)));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n\n  <!-- আয়ের হিস্ট্রি -->\n  <div class=\"dz76-29\">\n    <div class=\"dz76-22\">";
            out += &(esc(table.get("earnings_history").unwrap_or(&Value::Null)));
            out += "</div>\n    ";
            if get(stats, "history").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n      ";
            for h in get(stats, "history").as_array().cloned().unwrap_or_default() { let h = &h;
            out += "\n        <div class=\"dz76-30\">\n          <div>\n            <div class=\"dz76-31\">\n              ";
            out += &(esc(&json!(match get(h, "reason").as_str() { Some("signup") | Some("first_deposit") => format!("🎁 {}", t("ref_signup_bonus")), Some("loss_commission") => format!("💸 {}", t("ref_deposit_rate_commission")), _ => format!("💸 {}", js_replace(&t("ref_commission"), "{level}", &string_of(h.get("level")))) })));
            out += "\n            </div>\n            <div class=\"dz76-24\">\n              ";
            out += &(esc(&json!(or(get(h, "from_username"), &t("ref_user")))));
            out += " · ";
            out += &(esc(&json!(locale_day(h.get("created_at"), en))));
            out += "\n            </div>\n          </div>\n          <div class=\"dz76-32\">+";
            out += &(esc(&json!(fmt_n(h.get("amount")))));
            out += "</div>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"dz76-28\">";
            out += &(esc(table.get("no_earnings_yet").unwrap_or(&Value::Null)));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n</div>\n\n<script type=\"application/json\" id=\"profile-referralConfig\">";
            out += &(json_safe(json!({"referralCode": get(get(&l, "user"), "referral_code"), "baseUrl": get(&l, "baseUrl"), "link": ref_link})));
            out += "</script>\n<script src=\"/js/views/profile-referral.js\"></script>\n</body></html>\n";
            out
        }
        _ => return None,
    })
}

}

pub(crate) mod night5_sports {
//! views_sports পেজ — native Rust rendering (আগে views/*.ejs ছিল)। partials::render থেকে ডাকা হয়।
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
#[allow(unused_variables)]
pub(crate) fn page(root: &Path, name: &str, l: &Value, locals_json: &str, lang: &str, stamp: &str,
                     table: &Value, t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> Option<String> {
    let l = l.clone();
    Some(match name {
        "sports-index" => {

            let mut out = String::new();
            out += &(render(root, "head", locals_json, lang, stamp));
            out += "\n\n<!-- ==========================================================================\n     Sports Hub — রেফারেন্স স্ক্রিনশট (স্ক্রিন ৩) অনুযায়ী।\n     ডেটা আসে বিদ্যমান /matches/api/live এন্ডপয়েন্ট থেকে — কোনো বানানো ম্যাচ,\n     স্কোর বা odds দেখানো হয় না। matches টেবিলে odds কলাম নেই, তাই odds সারি\n     শুধু তখনই রেন্ডার হয় যখন API সত্যিই odds পাঠায়; নইলে \"বিস্তারিত\" লিংক।\n     ========================================================================== -->\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  .sp-topbar {\n    position: sticky; top: 0; z-index: 50;\n    display: flex; align-items: center; gap: 10px;\n    height: 52px; padding: 0 12px;\n    background: var(--bg-dark); border-bottom: 1px solid var(--border-glass);\n  }\n  .sp-topbar__back, .sp-topbar__act {\n    width: 34px; height: 34px; flex: 0 0 auto;\n    display: flex; align-items: center; justify-content: center;\n    background: none; border: none; cursor: pointer;\n    color: var(--text-main); font-size: 17px; text-decoration: none;\n  }\n  .sp-topbar__title {\n    flex: 1; text-align: center; font-size: 16px; font-weight: 700;\n    color: var(--text-main); margin: 0;\n  }\n\n  .sp-tabs {\n    display: flex; gap: 8px; overflow-x: auto;\n    padding: 10px 12px; scrollbar-width: none;\n    border-bottom: 1px solid var(--border-glass);\n  }\n  .sp-tabs::-webkit-scrollbar { display: none; }\n  .sp-tab {\n    flex: 0 0 auto; padding: 7px 15px; border-radius: 999px;\n    background: var(--bg-surface); border: 1px solid var(--border-glass);\n    color: var(--text-muted); font-size: 12.5px; font-weight: 600;\n    text-decoration: none; white-space: nowrap; cursor: pointer;\n  }\n  .sp-tab.active {\n    background: var(--red); border-color: var(--red);\n    color: #fff !important; -webkit-text-fill-color: #fff !important;\n  }\n\n  .sp-section-head { display: flex; align-items: center; gap: 10px; padding: 14px 12px 8px; }\n  .sp-live-chip {\n    display: inline-flex; align-items: center; gap: 5px;\n    color: var(--red-text) !important; -webkit-text-fill-color: var(--red-text) !important;\n    font-size: 12px; font-weight: 800; letter-spacing: .6px;\n  }\n  .sp-live-chip::before {\n    content: ''; width: 7px; height: 7px; border-radius: 50%;\n    background: var(--red); animation: livedot 1.4s ease-in-out infinite;\n  }\n  @keyframes livedot { 0%,100% { opacity: 1; transform: scale(1); } 50% { opacity: .3; transform: scale(1.4); } }\n  .sp-section-title { font-size: 13px; font-weight: 700; color: var(--text-main); margin: 0; }\n  .sp-section-head .sp-divider { width: 1px; height: 13px; background: var(--border-glass); }\n\n  .sp-list { display: flex; flex-direction: column; gap: 10px; padding: 0 12px 8px; }\n\n  .sp-match {\n    display: block; text-decoration: none;\n    background: var(--bg-surface); border: 1px solid var(--border-glass);\n    border-radius: 12px; overflow: hidden;\n  }\n  .sp-match__head { display: flex; align-items: center; justify-content: space-between; padding: 10px 12px 8px; }\n  .sp-match__league { font-size: 11.5px; font-weight: 700; color: var(--text-main); }\n  .sp-match__state { font-size: 11px; font-weight: 800; color: var(--red-text) !important; -webkit-text-fill-color: var(--red-text) !important; }\n  .sp-match__state.is-upcoming { color: var(--text-muted) !important; -webkit-text-fill-color: var(--text-muted) !important; font-weight: 600; }\n\n  .sp-match__teams { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 8px; padding: 0 12px 10px; }\n  .sp-team { display: flex; align-items: center; gap: 8px; min-width: 0; }\n  .sp-team.away { justify-content: flex-end; }\n  .sp-team__name { font-size: 12.5px; font-weight: 600; color: var(--text-main); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }\n  .sp-score { font-size: 15px; font-weight: 800; color: var(--text-main); white-space: nowrap; padding: 0 6px; }\n  .sp-score.is-time { font-size: 11.5px; font-weight: 600; color: var(--text-muted) !important; -webkit-text-fill-color: var(--text-muted) !important; }\n\n  .sp-odds { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; padding: 0 10px 10px; }\n  .sp-odd {\n    display: flex; align-items: center; justify-content: space-between;\n    padding: 8px 10px; border-radius: 8px;\n    background: var(--bg-surface-elevated); border: 1px solid var(--border-glass);\n    font-size: 12px; font-weight: 700; color: var(--text-main);\n  }\n  .sp-odd span:first-child { color: var(--text-muted) !important; -webkit-text-fill-color: var(--text-muted) !important; font-weight: 600; }\n\n  .sp-cta {\n    display: block; margin: 0 10px 10px; padding: 9px;\n    text-align: center; border-radius: 8px;\n    background: rgba(0, 143, 90, .14); border: 1px solid var(--secondary);\n    color: var(--secondary) !important; -webkit-text-fill-color: var(--secondary) !important;\n    font-size: 12px; font-weight: 700; text-decoration: none;\n  }\n\n  .sp-empty { padding: 28px 16px; text-align: center; color: var(--text-muted) !important; -webkit-text-fill-color: var(--text-muted) !important; font-size: 12.5px; }\n  .sp-skeleton { height: 92px; border-radius: 12px; background: var(--bg-surface); opacity: .55; }\n\n  .sp-cats { display: grid; grid-template-columns: repeat(2, 1fr); gap: 10px; padding: 8px 12px 24px; }\n  .sp-cat {\n    display: flex; align-items: center; gap: 10px; text-decoration: none;\n    background: var(--bg-surface); border: 1px solid var(--border-glass);\n    border-radius: 12px; padding: 14px 12px;\n  }\n  .sp-cat img { width: 34px; height: 34px; }\n  .sp-cat b { display: block; font-size: 13px; color: var(--text-main); }\n  .sp-cat small { font-size: 10.5px; color: var(--text-muted) !important; -webkit-text-fill-color: var(--text-muted) !important; }\n</style>\n\n<div class=\"sp-topbar\">\n  <a href=\"/\" class=\"sp-topbar__back\" aria-label=\"";
            out += &(esc(table.get("nav_home").unwrap_or(&Value::Null)));
            out += "\"><i class=\"fas fa-arrow-left\"></i></a>\n  <h1 class=\"sp-topbar__title\">";
            out += &(esc(table.get("nav_sports").unwrap_or(&Value::Null)));
            out += "</h1>\n  <button type=\"button\" class=\"sp-topbar__act\" id=\"spFilterBtn\" aria-label=\"";
            out += &(esc(table.get("all").unwrap_or(&Value::Null)));
            out += "\"><i class=\"fas fa-filter\"></i></button>\n  <a href=\"/matches\" class=\"sp-topbar__act\" aria-label=\"";
            out += &(esc(table.get("view_all").unwrap_or(&Value::Null)));
            out += "\"><i class=\"fas fa-search\"></i></a>\n</div>\n\n<div class=\"sp-tabs\" id=\"spTabs\" role=\"tablist\">\n  <button type=\"button\" class=\"sp-tab active\" data-filter=\"all\">";
            out += &(esc(table.get("all").unwrap_or(&Value::Null)));
            out += "</button>\n  <button type=\"button\" class=\"sp-tab\" data-filter=\"live\">";
            out += &(esc(table.get("cat_live").unwrap_or(&Value::Null)));
            out += "</button>\n  <button type=\"button\" class=\"sp-tab\" data-filter=\"football\">";
            out += &(esc(table.get("cat_football").unwrap_or(&Value::Null)));
            out += "</button>\n  <button type=\"button\" class=\"sp-tab\" data-filter=\"cricket\">";
            out += &(esc(table.get("cat_cricket").unwrap_or(&Value::Null)));
            out += "</button>\n</div>\n\n<div class=\"sp-section-head\">\n  <span class=\"sp-live-chip\">";
            out += &(te("md_live"));
            out += "</span>\n  <span class=\"sp-divider\"></span>\n  <h2 class=\"sp-section-title\">";
            out += &(esc(table.get("live_matches").unwrap_or(&Value::Null)));
            out += "</h2>\n</div>\n<div class=\"sp-list\" id=\"spLive\">\n  <div class=\"sp-skeleton\"></div>\n  <div class=\"sp-skeleton\"></div>\n</div>\n\n<div class=\"sp-section-head\">\n  <h2 class=\"sp-section-title\">";
            out += &(esc(table.get("matches_upcoming_title").unwrap_or(&Value::Null)));
            out += "</h2>\n</div>\n<div class=\"sp-list\" id=\"spUpcoming\">\n  <div class=\"sp-skeleton\"></div>\n</div>\n\n<div class=\"sp-cats\">\n  <a href=\"/matches/football\" class=\"sp-cat\">\n    <img src=\"/images/sports/football.svg\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" width=\"96\" height=\"96\">\n    <span><b>";
            out += &(esc(table.get("cat_football").unwrap_or(&Value::Null)));
            out += "</b><small>";
            out += &(esc(table.get("live_matches").unwrap_or(&Value::Null)));
            out += "</small></span>\n  </a>\n  <a href=\"/matches/cricket\" class=\"sp-cat\">\n    <img src=\"/images/sports/cricket.svg\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" width=\"96\" height=\"96\">\n    <span><b>";
            out += &(esc(table.get("cat_cricket").unwrap_or(&Value::Null)));
            out += "</b><small>";
            out += &(esc(table.get("live_matches").unwrap_or(&Value::Null)));
            out += "</small></span>\n  </a>\n  ";
            if l.get("features").is_none() || truthy(get(get(&l, "features"), "tournaments")) {
            out += "\n  <a href=\"/tournaments\" class=\"sp-cat\">\n    <img src=\"/images/sports/tournament.svg\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" width=\"96\" height=\"96\">\n    <span><b>";
            out += &(esc(table.get("cat_tournaments").unwrap_or(&Value::Null)));
            out += "</b><small>";
            out += &(esc(table.get("cat_leaderboard").unwrap_or(&Value::Null)));
            out += "</small></span>\n  </a>\n  ";
            }
            out += "\n  <a href=\"/matches\" class=\"sp-cat\">\n    <img src=\"/images/sports/live.svg\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" width=\"96\" height=\"96\">\n    <span><b>";
            out += &(esc(table.get("cat_live_matches").unwrap_or(&Value::Null)));
            out += "</b><small>";
            out += &(esc(table.get("all").unwrap_or(&Value::Null)));
            out += "</small></span>\n  </a>\n</div>\n\n<script type=\"application/json\" id=\"sports-indexConfig\">";
            out += &(json_safe(json!({"currentPage": if matches!(get(&l, "currentPage").as_str(), Some("football") | Some("cricket")) { get(&l, "currentPage").clone() } else { json!("all") }, "noMatches": table.get("no_matches_found").cloned().unwrap_or(Value::Null), "viewAll": table.get("view_all").cloned().unwrap_or(Value::Null)})));
            out += "</script>\n<script src=\"/js/views/sports-index.js\"></script>\n\n";
            out += &(render(root, "partials-footer", locals_json, lang, stamp));
            out += "\n";
            out += &(render(root, "bottom-nav", locals_json, lang, stamp));
            out += "\n";
            out += "\n";
            out += &(render(root, "partials-floating-promo", locals_json, lang, stamp));
            out += "\n</body></html>\n";
            out
        }
        "match-detail" => {

            let m = get(&l, "match");
            let teams = get(m, "teams").as_array().cloned().unwrap_or_default();
            let team_a = if truthy(get(m, "teams")) { teams.first().cloned().unwrap_or(Value::Null) }
                else { table.get("team_a").cloned().unwrap_or(Value::Null) };
            let team_b = if truthy(get(m, "teams")) { teams.get(1).cloned().unwrap_or(Value::Null) }
                else { table.get("team_b").cloned().unwrap_or(Value::Null) };
            let status_lc = or(get(m, "status"), "").to_lowercase();
            let is_live = status_lc.contains("live") || status_lc.contains("running")
                || status_lc.as_bytes().windows(7).any(|w| &w[..2] == b"in" && &w[3..] == b"play");
            let logo_ok = |v: &Value| -> bool {
                let s = text(v);
                let Some(rest) = s.strip_prefix("/images/teams/") else { return false };
                let Some((stem, ext)) = rest.rsplit_once('.') else { return false };
                stem.len() == 32 && stem.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                    && ["png", "jpg", "gif", "webp"].contains(&ext) };
            let mv = get(&l, "marketView");
            let fmt_vol = |v: Option<&Value>| -> String {
                match v { None | Some(Value::Null) => "–".into(), Some(x) => {
                    let n = js_num(Some(x));
                    if n >= 1e6 { format!("{:.1}M", n / 1e6) }
                    else if n >= 1e3 { format!("{:.1}k", n / 1e3) }
                    else { num_str(n.round()) } } } };
            let mut out = String::new();
            out += &(render(root, "head", locals_json, lang, stamp));
            out += "\n";
            out += &(render(root, "navbar", locals_json, lang, stamp));
            out += "\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz83-1 { padding-top: 14px; padding-bottom: 90px; }\n  .dz83-2 { padding: 16px; margin: 20px 0; }\n  .dz83-3 { color: var(--text-accent); }\n  .dz83-4 { padding: 50px 20px; }\n  .dz83-5 { font-size: 40px; margin-bottom: 12px; }\n  .dz83-6 { font-size: 16px; font-weight: 600; }\n  .dz83-7 { color: var(--text-muted); }\n  .dz83-8 { margin-top: 20px; padding-top: 16px; border-top: 1px dashed #334155; }\n  .dz83-9 { border-radius: 8px; padding: 10px 20px; }\n  .pulse-live { animation: pulselive 1.5s ease-in-out infinite; }\n  @keyframes pulselive { 0%, 100% { opacity: 1; } 50% { opacity: 0.4; } }\n\n  /* ===== Match detail: theme-independent colours (বাংলাদেশ গ্রিন থিমে কালো লেখা মিশে যেত) ===== */\n  .md-back {\n    display: inline-flex; align-items: center; gap: 6px;\n    color: #fff !important; text-decoration: none; font-weight: 600; font-size: 14px;\n    background: rgba(255,255,255,.14); border: 1px solid rgba(255,255,255,.22);\n    padding: 8px 14px; border-radius: 999px; margin-bottom: 12px;\n  }\n  .md-back:active { background: rgba(255,255,255,.26); }\n\n  .md-score {\n    background: linear-gradient(160deg, #0f172a 0%, #1e293b 100%);\n    border: 1px solid #334155; border-radius: 16px; overflow: hidden;\n    margin-bottom: 16px; color: #f8fafc;\n  }\n  .md-score-top {\n    display: flex; align-items: center; justify-content: space-between; gap: 8px;\n    padding: 10px 16px; background: rgba(0,0,0,.28);\n    font-size: 12px; font-weight: 700; letter-spacing: .4px; text-transform: uppercase; color: #cbd5e1;\n  }\n  .md-league { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }\n  .md-badge { flex-shrink: 0; padding: 3px 10px; border-radius: 999px; font-size: 11px; font-weight: 800; }\n  .md-badge-live { background: #dc2626; color: #fff; }\n  .md-badge-up { background: #334155; color: #e2e8f0; }\n  .md-dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; background: #fff; margin-right: 5px; }\n  .md-teams { padding: 6px 16px 12px; }\n  .md-team-row {\n    display: flex; align-items: center; gap: 12px; padding: 12px 0;\n    border-bottom: 1px solid rgba(148,163,184,.18);\n  }\n  .md-team-row:last-child { border-bottom: 0; }\n  .md-shirt {\n    width: 38px; height: 38px; border-radius: 50%; flex-shrink: 0;\n    display: flex; align-items: center; justify-content: center;\n    font-weight: 800; font-size: 15px; color: #fff;\n  }\n  .md-shirt-a { background: #2563eb; }\n  .md-shirt-b { background: #ea580c; }\n  .md-logo { object-fit: contain; background: #fff; border-radius: 50%; padding: 2px; }\n  .md-team-name { flex: 1; font-size: 17px; font-weight: 700; color: #f8fafc; min-width: 0; }\n  .md-team-score { font-size: 20px; font-weight: 800; color: #fff; font-variant-numeric: tabular-nums; }\n  .md-overs { padding: 0 16px 14px; font-size: 13px; color: #94a3b8; }\n  .md-status { padding: 0 16px 14px; font-size: 13px; font-weight: 600; color: #fbbf24; }\n\n  .market-box {\n    background: #1f2937; border-radius: 14px; margin-bottom: 14px;\n    overflow: hidden; border: 1px solid #334155;\n  }\n  .market-header {\n    padding: 13px 16px; background: #111827; font-weight: 800; font-size: 15px;\n    color: #fbbf24; display: flex; align-items: center; gap: 8px;\n  }\n  .market-row {\n    display: flex; align-items: center; gap: 12px;\n    padding: 12px 16px; border-top: 1px solid #334155; background: #1f2937;\n  }\n  .market-team { flex: 1; font-size: 16px; font-weight: 700; color: #f8fafc; min-width: 0; }\n  .odds {\n    padding: 12px 16px; border-radius: 10px; font-weight: 800; font-size: 17px;\n    min-width: 88px; text-align: center; cursor: pointer; user-select: none;\n    transition: transform .08s ease, filter .15s ease;\n  }\n  .odds:active { transform: scale(.95); }\n  /* Back = নীল, Lay = গোলাপী (এক্সচেঞ্জ সাইটের প্রচলিত রঙ) */\n  .back { background: #72bbef; color: #0b2540; }\n  .back:hover { filter: brightness(1.06); }\n  .lay { background: #faa9ba; color: #4a0d1c; }\n  .lay:hover { filter: brightness(1.06); }\n\n  .md-empty { background: #1f2937; border: 1px solid #334155; border-radius: 14px; color: #f8fafc; }\n  .md-empty .dz83-7 { color: #94a3b8; }\n\n  /* ===== ট্যাব ===== */\n  .md-tabs {\n    display: flex; gap: 6px; overflow-x: auto; padding: 4px 2px 10px; margin-bottom: 4px;\n    -webkit-overflow-scrolling: touch; scrollbar-width: none;\n  }\n  .md-tabs::-webkit-scrollbar { display: none; }\n  .md-tab {\n    flex-shrink: 0; border: 1px solid rgba(255,255,255,.25); background: rgba(0,0,0,.25);\n    color: #fff; font-weight: 700; font-size: 13px; padding: 8px 16px; border-radius: 999px; cursor: pointer;\n  }\n  .md-tab.active { background: #f59e0b; border-color: #f59e0b; color: #111; }\n\n  /* ===== মার্কেট কার্ড: ভাঁজযোগ্য, রানার গ্রিড ===== */\n  .market-box.hidden-by-tab { display: none; }\n  .market-header { cursor: pointer; justify-content: space-between; user-select: none; }\n  .market-header .mh-title { display: flex; align-items: center; gap: 8px; min-width: 0; line-height: 1.3; }\n  .market-header .mh-toggle { flex-shrink: 0; font-size: 18px; color: #94a3b8; transition: transform .2s; }\n  .market-box.collapsed .mh-toggle { transform: rotate(-90deg); }\n  .market-box.collapsed .market-body { display: none; }\n  .market-grid { display: grid; gap: 1px; background: #334155; }\n  .market-grid.cols-2 { grid-template-columns: 1fr 1fr; }\n  .market-grid.cols-3 { grid-template-columns: 1fr 1fr 1fr; }\n  .market-grid.cols-1 { grid-template-columns: 1fr; }\n  .market-cell {\n    background: #1f2937; color: #f8fafc; padding: 12px 10px; text-align: center; cursor: pointer;\n    display: flex; flex-direction: column; align-items: center; gap: 6px; min-width: 0;\n    transition: background .15s;\n  }\n  .market-cell:active { background: #273449; }\n  .market-cell .mc-label { font-size: 13px; font-weight: 700; color: #e2e8f0; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .market-cell .odds { min-width: 0; width: 100%; padding: 10px 0; font-size: 16px; }\n  .market-cell.selected { background: #14532d; }\n  /* Lay cell, odds flash, suspension */\n  .market-cell .odds.lay { background: #f4a6b8; color: #111; margin-top: 4px; }\n  .market-cell .odds { transition: background-color .35s ease, color .35s ease; }\n  .odds.flash-up { background: #16a34a !important; color: #fff !important; }\n  .odds.flash-down { background: #dc2626 !important; color: #fff !important; }\n  .market-cell.runner-suspended, .market-box.market-suspended .market-cell, .odds.price-unavailable {\n    opacity: .4; filter: grayscale(1); pointer-events: none; cursor: not-allowed;\n  }\n  .market-box.market-suspended .market-header::after { content: 'SUSPENDED'; font-size: 10px; font-weight: 800; color: #f87171; margin-left: 8px; }\n  /* Suspension overlay: blurs the market body and blocks clicks while the market is suspended */\n  .market-body { position: relative; }\n  .susp-overlay { display: none; position: absolute; inset: 0; z-index: 5; align-items: center; justify-content: center;\n    background: rgba(15,23,42,.55); -webkit-backdrop-filter: blur(3px); backdrop-filter: blur(3px); }\n  .susp-overlay span { color: #f87171; font-weight: 800; letter-spacing: .08em; text-transform: uppercase; }\n  .market-box.market-suspended .susp-overlay { display: flex; }\n  /* On-screen numeric keypad */\n  .bs-keypad { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin: 8px 0; }\n  .bs-key { border: 0; border-radius: 8px; padding: 12px 0; font-size: 18px; font-weight: 700; background: #1f2937; color: #fff; }\n  .bs-key:active { background: #374151; }\n  .bs-key-fn { background: #334155; }\n  .bs-side-tag { font-size: 11px; font-weight: 800; padding: 2px 6px; border-radius: 4px; margin-right: 6px; background: #1e3a5f; color: #fff; }\n  /* My Bets rows */\n  .mb-item { padding: 10px 14px; border-bottom: 1px solid #1f2937; font-size: 13px; }\n  .mb-top { display: flex; gap: 8px; align-items: center; }\n  .mb-match { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .mb-side { font-size: 10px; font-weight: 800; padding: 2px 6px; border-radius: 4px; background: #1e3a5f; color: #fff; }\n  .mb-side-lay { background: #9d174d; }\n  .mb-status { font-size: 11px; font-weight: 700; }\n  .mb-won .mb-status { color: #4ade80; } .mb-lost .mb-status { color: #f87171; } .mb-void .mb-status { color: #fbbf24; }\n  .mb-sel { color: #94a3b8; margin: 4px 0; }\n  .mb-figs { display: flex; gap: 14px; flex-wrap: wrap; } .mb-figs small { display: block; color: #94a3b8; font-size: 10px; }\n  .mb-note { padding: 18px; text-align: center; color: #94a3b8; } .mb-err { color: #f87171; }\n  .mb-more { display: block; margin: 10px auto; padding: 8px 18px; border: 0; border-radius: 16px; background: #1f2937; color: #fff; }\n  .bs-return[hidden] { display: none; }\n  /* SUSPEND overlay: blurred, unclickable */\n  .market-cell { position: relative; }\n  .market-cell.runner-suspended::after, .market-box.market-suspended .market-cell::after {\n    content: 'SUSPEND'; position: absolute; inset: 0; display: flex; align-items: center; justify-content: center;\n    background: rgba(15,23,42,.55); backdrop-filter: blur(2px); color: #f87171; font-size: 11px; font-weight: 800; letter-spacing: 1px;\n  }\n  .vol { display: block; font-size: 10px; color: #94a3b8; min-height: 12px; line-height: 12px; }\n  /* Live scoreboard */\n  .lb { background: #111827; border: 1px solid #1f2937; border-radius: 12px; padding: 12px; margin: 10px 0; color: #e5e7eb; }\n  .lb:empty { display: none; }\n  .lb-main { font-size: 22px; font-weight: 800; color: #fbbf24; }\n  .lb-sub { font-size: 12px; color: #94a3b8; margin-left: 8px; font-weight: 600; }\n  .lb table { width: 100%; border-collapse: collapse; font-size: 12px; margin-top: 8px; }\n  .lb th { color: #64748b; font-weight: 600; text-align: right; padding: 2px 4px; }\n  .lb td { text-align: right; padding: 3px 4px; }\n  .lb th:first-child, .lb td:first-child { text-align: left; }\n  .lb .strike td:first-child::after { content: ' *'; color: #fbbf24; }\n  .lb-balls { display: flex; gap: 6px; margin-top: 10px; flex-wrap: wrap; align-items: center; }\n  .lb-ball { width: 28px; height: 28px; border-radius: 50%; display: inline-flex; align-items: center; justify-content: center; font-size: 12px; font-weight: 800; background: #1f2937; color: #e5e7eb; }\n  .lb-ball.b4 { background: #2563eb; color: #fff; } .lb-ball.b6 { background: #16a34a; color: #fff; } .lb-ball.bW { background: #dc2626; color: #fff; }\n  .lb-pill { display: inline-block; padding: 2px 10px; border-radius: 999px; background: #dc2626; color: #fff; font-size: 12px; font-weight: 800; }\n  .lb-mom { height: 6px; background: #7c2d12; border-radius: 3px; margin-top: 10px; overflow: hidden; }\n  .lb-mom > i { display: block; height: 100%; background: #0ea5e9; transition: width .6s ease; }\n  /* Keypad */\n  .bs-kp-toggle { background: none; border: 0; color: #93c5fd; font-size: 12px; font-weight: 700; margin: 0 0 8px; cursor: pointer; }\n  .bs-keypad { display: none; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-bottom: 12px; }\n  .bs-keypad.open { display: grid; }\n  .bs-key { padding: 12px 0; border-radius: 8px; border: 1px solid #334155; background: #1e293b; color: #f8fafc; font-size: 18px; font-weight: 700; cursor: pointer; }\n  .bs-key:active { background: #334155; }\n  /* My Bets drawer */\n  .mb-fab { position: fixed; right: 12px; bottom: 84px; z-index: 900; padding: 10px 16px; border-radius: 999px; border: 0; background: #f59e0b; color: #111; font-weight: 800; cursor: pointer; box-shadow: 0 4px 14px rgba(0,0,0,.4); }\n  .mb-count { background: #111; color: #fbbf24; border-radius: 9px; padding: 0 6px; font-size: 11px; margin-left: 4px; }\n  .mb-count:empty { display: none; }\n  .mb-drawer { position: fixed; top: 0; right: 0; bottom: 0; width: min(420px, 100%); z-index: 1100; background: #0f172a; color: #e5e7eb; transform: translateX(100%); transition: transform .25s ease; display: flex; flex-direction: column; box-shadow: -6px 0 20px rgba(0,0,0,.5); }\n  .mb-drawer.open { transform: translateX(0); }\n  .mb-head { display: flex; justify-content: space-between; align-items: center; padding: 14px; border-bottom: 1px solid #1f2937; font-size: 16px; }\n  .mb-head button { background: none; border: 0; color: #e5e7eb; font-size: 24px; cursor: pointer; }\n  .mb-list { overflow-y: auto; padding: 10px; flex: 1; }\n  .mb-card { background: #1e293b; border-radius: 10px; padding: 10px; margin-bottom: 8px; border-left: 4px solid #64748b; font-size: 12px; }\n  .mb-card.back { border-left-color: #3b82f6; } .mb-card.lay { border-left-color: #f4a6b8; }\n  .mb-row { display: flex; justify-content: space-between; gap: 8px; margin-top: 3px; color: #94a3b8; }\n  .mb-row b { color: #e5e7eb; }\n  .mb-title { font-weight: 800; font-size: 13px; color: #f8fafc; }\n  .mb-st { padding: 1px 8px; border-radius: 8px; font-weight: 800; font-size: 11px; }\n  .mb-st.pending { background: #78350f; color: #fbbf24; } .mb-st.won { background: #14532d; color: #4ade80; } .mb-st.lost { background: #7f1d1d; color: #fca5a5; }\n  .md-tab-empty { display: none; text-align: center; color: #fff; padding: 30px 10px; font-weight: 600; }\n\n  /* ===== বেট স্লিপ (alert/prompt/confirm-এর বদলে) ===== */\n  .bs-overlay {\n    position: fixed; inset: 0; z-index: 10050; background: rgba(0,0,0,.6);\n    display: none; align-items: flex-end; justify-content: center;\n  }\n  .bs-overlay.open { display: flex; }\n  .bs-sheet {\n    width: 100%; max-width: 480px; background: #111827; color: #f8fafc;\n    border-radius: 20px 20px 0 0; border: 1px solid #334155; border-bottom: 0;\n    padding: 18px 16px calc(18px + env(safe-area-inset-bottom, 0px));\n    animation: bsUp .22s ease both;\n  }\n  @keyframes bsUp { from { transform: translateY(40px); opacity: 0; } to { transform: none; opacity: 1; } }\n  .bs-head { display: flex; align-items: flex-start; justify-content: space-between; gap: 10px; margin-bottom: 12px; }\n  .bs-title { font-size: 12px; color: #94a3b8; font-weight: 700; text-transform: uppercase; letter-spacing: .4px; }\n  .bs-market { font-size: 14px; color: #fbbf24; font-weight: 700; margin-top: 2px; }\n  .bs-close { background: #334155; color: #fff; border: 0; width: 32px; height: 32px; border-radius: 50%; font-size: 18px; cursor: pointer; flex-shrink: 0; }\n  .bs-pick { display: flex; align-items: center; justify-content: space-between; background: #1f2937; border-radius: 12px; padding: 12px 14px; margin-bottom: 14px; }\n  .bs-pick-name { font-weight: 800; font-size: 16px; }\n  .bs-pick-odd { background: #72bbef; color: #0b2540; font-weight: 800; padding: 6px 14px; border-radius: 8px; font-size: 16px; }\n  .bs-sheet.is-lay .bs-pick-odd { background: #faa9ba; color: #4a0d1c; }\n  .bs-side-tag { font-size: 11px; font-weight: 900; letter-spacing: .6px; text-transform: uppercase; padding: 4px 8px; border-radius: 6px; background: #72bbef; color: #0b2540; margin-right: 8px; }\n  .bs-sheet.is-lay .bs-side-tag { background: #faa9ba; color: #4a0d1c; }\n  .bs-pick-name { flex: 1; min-width: 0; }\n  .bs-liab { display: none; }\n  .bs-sheet.is-lay .bs-liab { display: flex; }\n  .bs-sheet.is-lay .bs-liab b { color: #fca5a5; }\n  .bs-label { font-size: 12px; color: #94a3b8; font-weight: 600; margin-bottom: 6px; display: block; }\n  .bs-input {\n    width: 100%; box-sizing: border-box; background: #0f172a; border: 1px solid #475569; border-radius: 12px;\n    color: #fff; font-size: 20px; font-weight: 800; padding: 12px 14px; outline: none;\n  }\n  .bs-input:focus { border-color: #22c55e; }\n  .bs-chips { display: flex; gap: 8px; margin: 10px 0 14px; flex-wrap: wrap; }\n  .bs-chip { flex: 1; min-width: 56px; background: #1f2937; color: #e2e8f0; border: 1px solid #334155; border-radius: 10px; padding: 9px 0; font-weight: 700; cursor: pointer; }\n  .bs-chip:active { background: #334155; }\n  .bs-return { display: flex; justify-content: space-between; font-size: 14px; color: #cbd5e1; margin-bottom: 14px; }\n  .bs-return b { color: #4ade80; font-size: 16px; }\n  .bs-error { color: #fca5a5; font-size: 13px; font-weight: 600; min-height: 18px; margin-bottom: 8px; }\n  .bs-actions { display: flex; gap: 10px; }\n  .bs-btn { flex: 1; border: 0; border-radius: 12px; padding: 14px; font-weight: 800; font-size: 15px; cursor: pointer; }\n  .bs-btn-cancel { background: #334155; color: #fff; }\n  .bs-btn-place { background: #22c55e; color: #06240f; flex: 2; }\n  .bs-btn:disabled { opacity: .55; cursor: not-allowed; }\n  .bs-login { display: block; text-align: center; text-decoration: none; }\n\n  /* ===== টোস্ট ===== */\n  .mb-fab { position: fixed; right: 14px; bottom: 80px; z-index: 40; border: 0; border-radius: 22px; padding: 10px 16px; background: #0f6cbd; color: #fff; font-weight: 700; cursor: pointer; box-shadow: 0 4px 14px rgba(0,0,0,.3); }\n  .mb-panel { position: fixed; left: 0; right: 0; bottom: 0; z-index: 60; max-height: 75vh; overflow-y: auto; background: #111827; color: #e5e7eb; border-radius: 16px 16px 0 0; padding: 14px; transform: translateY(105%); transition: transform .25s; box-shadow: 0 -6px 24px rgba(0,0,0,.45); }\n  .mb-panel.open { transform: translateY(0); }\n  .mb-head { display: flex; justify-content: space-between; align-items: center; font-weight: 700; margin-bottom: 8px; }\n  .mb-close { background: none; border: 0; color: #9ca3af; font-size: 22px; cursor: pointer; }\n  .mb-item { border: 1px solid #263244; border-left: 4px solid #6b7280; border-radius: 10px; padding: 10px; margin-bottom: 8px; font-size: 14px; }\n  .mb-item.won { border-left-color: #22c55e; } .mb-item.lost { border-left-color: #ef4444; } .mb-item.pending { border-left-color: #f59e0b; }\n  .mb-row { display: flex; justify-content: space-between; gap: 8px; } .mb-mut { color: #9ca3af; font-size: 12px; }\n  .mb-st { font-weight: 700; font-size: 12px; }\n  .md-toast {\n    position: fixed; left: 50%; bottom: 100px; transform: translateX(-50%) translateY(20px);\n    z-index: 10060; max-width: 90vw; padding: 12px 18px; border-radius: 12px; font-weight: 700; font-size: 14px;\n    color: #fff; background: #111827; border: 1px solid #334155; box-shadow: 0 8px 24px rgba(0,0,0,.5);\n    opacity: 0; pointer-events: none; transition: opacity .2s, transform .2s;\n  }\n  .md-toast.show { opacity: 1; transform: translateX(-50%) translateY(0); }\n  .md-toast.ok { border-color: #22c55e; }\n  .md-toast.err { border-color: #ef4444; }\n</style>\n\n<div class=\"container dz83-1\">\n\n  ";
            out += "\n  <a href=\"/matches\" class=\"md-back\">← ";
            out += &(esc(table.get("back_to_all_matches").unwrap_or(&Value::Null)));
            out += "</a>\n\n  <!-- Match Header -->\n  <div class=\"md-score\">\n    <div class=\"md-score-top\">\n      <span class=\"md-league\">";
            out += &(esc(&json!(or(get(m, "league"), &or(get(m, "sport"), "")))));
            out += "</span>\n      ";
            if is_live {
            out += "\n        <span class=\"md-badge md-badge-live\" id=\"md-badge\"><span class=\"md-dot pulse-live\"></span>";
            out += &(te("md_live"));
            out += "</span>\n      ";
            } else {
            out += "\n        <span class=\"md-badge md-badge-up\" id=\"md-badge\">";
            out += &(esc(&json!(or(get(m, "status"), &text(table.get("upcoming_matches").unwrap_or(&Value::Null))))));
            out += "</span>\n      ";
            }
            out += "\n    </div>\n    <div class=\"md-teams\">\n      <div class=\"md-team-row\">\n        ";
            if truthy(get(m, "logo_a")) && logo_ok(get(m, "logo_a")) {
            out += "<img class=\"md-shirt md-logo\" src=\"";
            out += &(esc(get(m, "logo_a")));
            out += "\" alt=\"";
            out += &(esc(&team_a));
            out += "\" width=\"36\" height=\"36\" loading=\"lazy\">";
            } else {
            out += "<div class=\"md-shirt md-shirt-a\">";
            out += &(esc(&json!(string_of(Some(&team_a)).chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default())));
            out += "</div>";
            }
            out += "\n        <div class=\"md-team-name\">";
            out += &(esc(&team_a));
            out += "</div>\n        <div class=\"md-team-score\" id=\"score-a\">";
            out += &(esc(&json!(or(get(m, "score_a"), ""))));
            out += "</div>\n      </div>\n      <div class=\"md-team-row\">\n        ";
            if truthy(get(m, "logo_b")) && logo_ok(get(m, "logo_b")) {
            out += "<img class=\"md-shirt md-logo\" src=\"";
            out += &(esc(get(m, "logo_b")));
            out += "\" alt=\"";
            out += &(esc(&team_b));
            out += "\" width=\"36\" height=\"36\" loading=\"lazy\">";
            } else {
            out += "<div class=\"md-shirt md-shirt-b\">";
            out += &(esc(&json!(string_of(Some(&team_b)).chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default())));
            out += "</div>";
            }
            out += "\n        <div class=\"md-team-name\">";
            out += &(esc(&team_b));
            out += "</div>\n        <div class=\"md-team-score\" id=\"score-b\">";
            out += &(esc(&json!(or(get(m, "score_b"), ""))));
            out += "</div>\n      </div>\n    </div>\n    <div class=\"md-overs\" id=\"md-overs\">";
            out += &(esc(&json!(or(get(m, "overs"), ""))));
            out += "</div>\n    ";
            if is_live && truthy(get(m, "status")) {
            out += "<div class=\"md-status\">";
            out += &(esc(get(m, "status")));
            out += "</div>";
            }
            out += "\n    ";
            if truthy(get(&l, "matchStale")) {
            out += "<div class=\"md-status md-stale\" role=\"alert\">";
            out += &(esc(table.get("matches_stale_badge").unwrap_or(&Value::Null)));
            out += "</div>";
            }
            out += "\n  </div>\n\n  <div class=\"lb\" id=\"liveBoard\"></div>\n\n  <!-- Dynamic Markets -->\n  ";
            if truthy(mv) && (get(mv, "markets").as_array().map_or(0, |a| a.len()) > 0 || get(mv, "tabs").as_array().map_or(0, |a| a.len()) > 1) {
            out += "\n    <div class=\"md-tabs\" id=\"mdTabs\">\n      ";
            for (i, tab) in get(mv, "tabs").as_array().cloned().unwrap_or_default().iter().enumerate() { let tab = tab;
            out += "\n        <button type=\"button\" class=\"md-tab";
            out += &(esc(&json!(if i == 0 { " active" } else { "" })));
            out += "\" data-tab=\"";
            out += &(esc(get(tab, "id")));
            out += "\">";
            out += &(esc(get(tab, "label")));
            out += "</button>\n      ";
            }
            out += "\n    </div>\n\n    ";
            out += "\n    ";
            for market in get(mv, "markets").as_array().cloned().unwrap_or_default() { let market = &market; let cols = match get(market, "runners").as_array().map_or(0, |a| a.len()) { 2 => 2, 0 | 1 => 1, _ => 3 };
            out += "\n      <div class=\"market-box";
            out += &(esc(&json!(if get(market, "status").as_str() == Some("suspended") { " market-suspended" } else { "" })));
            out += "\" data-market-id=\"";
            out += &(esc(get(market, "id")));
            out += "\" data-cat=\"";
            out += &(esc(get(market, "category")));
            out += "\" data-pop=\"";
            out += &(esc(&json!(if truthy(get(market, "popular")) { "1" } else { "0" })));
            out += "\">\n        <div class=\"market-header\" data-toggle>\n          <span class=\"mh-title\">";
            out += &(esc(&json!(if matches!(get(market, "type").as_str(), Some("bookmaker") | Some("match_odds")) { "🏆" } else { "⚡" })));
            out += " ";
            out += &(esc(get(market, "name")));
            out += "</span>\n          <span class=\"mh-toggle\">▾</span>\n        </div>\n        <div class=\"market-body\">\n          <div class=\"susp-overlay\" aria-hidden=\"true\"><span>";
            out += &(esc(table.get("market_suspended").unwrap_or(&Value::Null)));
            out += "</span></div>\n          <div class=\"market-grid cols-";
            out += &(esc(&json!(cols.to_string())));
            out += "\">\n            ";
            for r in get(market, "runners").as_array().cloned().unwrap_or_default() { let r = &r;
            out += "\n              <div class=\"market-cell";
            out += &(esc(&json!(if get(r, "status").as_str() == Some("suspended") { " runner-suspended" } else { "" })));
            out += "\" data-runner=\"";
            out += &(esc(get(r, "key")));
            out += "\">\n                <span class=\"mc-label\">";
            out += &(esc(get(r, "label")));
            out += "</span>\n                <div class=\"odds back\"\n                     data-bet-type=\"back\"\n                     data-market-id=\"";
            out += &(esc(get(market, "id")));
            out += "\"\n                     data-market-name=\"";
            out += &(esc(get(market, "name")));
            out += "\"\n                     data-runner=\"";
            out += &(esc(get(r, "key")));
            out += "\"\n                     data-label=\"";
            out += &(esc(get(r, "label")));
            out += "\"\n                     data-odd=\"";
            out += &(esc(get(r, "odd")));
            out += "\"";
            out += &(if get(r, "status").as_str() == Some("suspended") || get(market, "status").as_str() == Some("suspended") { " aria-disabled=\"true\"".into() } else { String::new() });
            out += ">";
            out += &(esc(get(r, "odd")));
            out += "</div>\n                <small class=\"vol\" data-vol=\"back\">";
            out += &(esc(&json!(fmt_vol(r.get("backSize")))));
            out += "</small>\n                ";
            if truthy(get(r, "lay")) {
            out += "\n                <div class=\"odds lay\"\n                     data-bet-type=\"lay\"\n                     data-market-id=\"";
            out += &(esc(get(market, "id")));
            out += "\"\n                     data-market-name=\"";
            out += &(esc(get(market, "name")));
            out += "\"\n                     data-runner=\"";
            out += &(esc(get(r, "key")));
            out += "\"\n                     data-label=\"";
            out += &(esc(get(r, "label")));
            out += "\"\n                     data-odd=\"";
            out += &(esc(get(r, "lay")));
            out += "\"";
            out += &(if get(r, "status").as_str() == Some("suspended") || get(market, "status").as_str() == Some("suspended") { " aria-disabled=\"true\"".into() } else { String::new() });
            out += ">";
            out += &(esc(get(r, "lay")));
            out += "</div>\n                <small class=\"vol\" data-vol=\"lay\">";
            out += &(esc(&json!(fmt_vol(r.get("laySize")))));
            out += "</small>\n                ";
            }
            out += "\n              </div>\n            ";
            }
            out += "\n          </div>\n        </div>\n      </div>\n    ";
            }
            out += "\n    <div class=\"md-tab-empty\" id=\"mdTabEmpty\">";
            out += &(esc(&json!(t("waiting_live_feed"))));
            out += "</div>\n  ";
            } else {
            out += "\n    <div class=\"md-empty text-center dz83-4\">\n      <div class=\"dz83-5\">⏳</div>\n      <p class=\"dz83-6\">";
            out += &(esc(table.get("betting_options_soon").unwrap_or(&Value::Null)));
            out += "</p>\n      <small class=\"dz83-7\">";
            out += &(esc(table.get("check_back_later_short").unwrap_or(&Value::Null)));
            out += "</small>\n\n      ";
            if truthy(get(&l, "user")) && get(get(&l, "user"), "role").as_str() == Some("admin") {
            out += "\n        <div class=\"dz83-8\">\n          <a href=\"/admin/markets/";
            out += &(esc(get(m, "id")));
            out += "\" class=\"btn btn-primary dz83-9\">\n            ";
            out += &(esc(table.get("add_market_admin").unwrap_or(&Value::Null)));
            out += "\n          </a>\n        </div>\n      ";
            }
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n\n<!-- বেট স্লিপ -->\n<div class=\"bs-overlay\" id=\"bsOverlay\" aria-hidden=\"true\">\n  <div class=\"bs-sheet\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"bsTitle\">\n    <div class=\"bs-head\">\n      <div>\n        <div class=\"bs-title\" id=\"bsTitle\">";
            out += &(esc(table.get("bet_slip_title").unwrap_or(&Value::Null)));
            out += "</div>\n        <div class=\"bs-market\" id=\"bsMarket\"></div>\n      </div>\n      <button type=\"button\" class=\"bs-close\" id=\"bsClose\" aria-label=\"";
            out += &(te("ann_close"));
            out += "\">×</button>\n    </div>\n    <div class=\"bs-pick\"><span class=\"bs-side-tag\" id=\"bsSideTag\"></span><span class=\"bs-pick-name\" id=\"bsPick\"></span><span class=\"bs-pick-odd\" id=\"bsOdd\"></span></div>\n    <label class=\"bs-label\" for=\"bsStake\">";
            out += &(esc(table.get("bet_slip_stake").unwrap_or(&Value::Null)));
            out += "</label>\n    <input type=\"number\" inputmode=\"numeric\" min=\"1\" step=\"1\" class=\"bs-input\" id=\"bsStake\" value=\"50\">\n    <div class=\"bs-chips\" id=\"bsChips\">\n      <button type=\"button\" class=\"bs-chip\" data-add=\"50\">+50</button>\n      <button type=\"button\" class=\"bs-chip\" data-add=\"100\">+100</button>\n      <button type=\"button\" class=\"bs-chip\" data-add=\"500\">+500</button>\n      <button type=\"button\" class=\"bs-chip\" data-add=\"1000\">+1000</button>\n    </div>\n    <button type=\"button\" class=\"bs-kp-toggle\" id=\"bsKpToggle\">";
            out += &(te("ui_keypad"));
            out += "</button>\n    <div class=\"bs-keypad\" id=\"bsKeypad\">\n      ";
            for k in ["1","2","3","4","5","6","7","8","9","C","0","⌫"] {
            out += "\n        <button type=\"button\" class=\"bs-key\" data-key=\"";
            out += &(esc(&json!(k)));
            out += "\">";
            out += &(esc(&json!(k)));
            out += "</button>\n      ";
            }
            out += "\n    </div>\n    <div class=\"bs-return\"><span id=\"bsReturnLabel\">";
            out += &(esc(table.get("bet_slip_return").unwrap_or(&Value::Null)));
            out += "</span><b id=\"bsReturn\">0</b></div>\n    <div class=\"bs-return\" id=\"bsLiabRow\" hidden><span id=\"bsLiabLabel\">";
            out += &(te("ui_liability"));
            out += "</span><b id=\"bsLiab\">0</b></div>\n    <div class=\"bs-error\" id=\"bsError\" role=\"alert\"></div>\n    <div class=\"bs-actions\">\n      <button type=\"button\" class=\"bs-btn bs-btn-cancel\" id=\"bsCancel\">";
            out += &(esc(table.get("bet_slip_cancel").unwrap_or(&Value::Null)));
            out += "</button>\n      ";
            if truthy(get(&l, "user")) {
            out += "\n        <button type=\"button\" class=\"bs-btn bs-btn-place\" id=\"bsPlace\">";
            out += &(esc(table.get("bet_slip_place").unwrap_or(&Value::Null)));
            out += "</button>\n      ";
            } else {
            out += "\n        <a href=\"/login\" class=\"bs-btn bs-btn-place bs-login\">";
            out += &(esc(table.get("login_to_bet").unwrap_or(&Value::Null)));
            out += "</a>\n      ";
            }
            out += "\n    </div>\n  </div>\n</div>\n";
            if truthy(get(&l, "user")) {
            out += "\n<button type=\"button\" class=\"mb-fab\" id=\"mbOpen\">";
            out += &(te("my_bets"));
            out += " <span class=\"mb-count\" id=\"mbCount\"></span></button>\n<aside class=\"mb-drawer\" id=\"mbDrawer\" aria-hidden=\"true\" aria-label=\"";
            out += &(te("my_bets"));
            out += "\">\n  <div class=\"mb-head\"><b>";
            out += &(te("my_bets"));
            out += "</b><button type=\"button\" id=\"mbClose\" aria-label=\"";
            out += &(te("ann_close"));
            out += "\">×</button></div>\n  <div class=\"mb-list\" id=\"mbList\"></div>\n</aside>\n";
            }
            out += "\n<div class=\"md-toast\" id=\"mdToast\" role=\"status\" aria-live=\"polite\"></div>\n";
            if truthy(get(&l, "user")) {
            out += "\n<button type=\"button\" class=\"mb-fab\" id=\"mbOpen\">";
            out += &(esc(table.get("my_bets").unwrap_or(&Value::Null)));
            out += "</button>\n<div class=\"mb-panel\" id=\"mbPanel\" aria-hidden=\"true\">\n  <div class=\"mb-head\"><span>";
            out += &(esc(table.get("my_bets").unwrap_or(&Value::Null)));
            out += "</span><button type=\"button\" class=\"mb-close\" id=\"mbClose\" aria-label=\"";
            out += &(te("ann_close"));
            out += "\">×</button></div>\n  <div id=\"mbList\"></div>\n</div>\n";
            }
            out += "\n\n<script type=\"application/json\" id=\"match-detailConfig\">";
            out += &(json_safe(json!({
                "loggedIn": truthy(get(&l, "user")),
                "matchId": get(m, "id"),
                "loginToBet": table.get("login_to_bet").cloned().unwrap_or(Value::Null),
                "minBetMsg": table.get("min_bet_msg").cloned().unwrap_or(Value::Null),
                "betConfirmMsg": table.get("bet_confirm_msg").cloned().unwrap_or(Value::Null),
                "networkError": table.get("network_error").cloned().unwrap_or(Value::Null),
                "minBet": get(&l, "minBet"),
                "maxBet": get(&l, "maxBet"),
                "sessionExpired": table.get("bet_slip_session_expired").cloned().unwrap_or(Value::Null),
                "returnLabel": table.get("bet_slip_return").cloned().unwrap_or(Value::Null),
                "profitLabel": t("bet_slip_profit_if_wins"),
                "liabilityLabel": t("bet_slip_liability"),
                "suspendedMsg": t("runner_suspended"),
                "sport": get(m, "sport"),
                "live": if truthy(get(m, "live")) { get(m, "live").clone() } else { Value::Null },
                "isLive": matches!(status_lc.as_str(), "live" | "inplay" | "in_play" | "in-play"),
                "waitingMsg": t("waiting_live_feed"),
                "teamA": teams.first().cloned().unwrap_or(Value::Null),
                "teamB": teams.get(1).cloned().unwrap_or(Value::Null)})));
            out += "</script>\n<script src=\"/js/views/match-detail.js\"></script>\n\n";
            out += &(render(root, "bottom-nav", locals_json, lang, stamp));
            out += "\n</body>\n</html>\n";
            out
        }
        _ => return None,
    })
}

}

pub(crate) mod night7_profile {
//! night-batch-7 profile পেজ — native Rust rendering (partials.rs থেকে আলাদা ফাইল)।
//! helper গুলো partials.rs থেকে হুবহু নকল করা, যাতে এই ফাইল নিজে নিজেই সম্পূর্ণ থাকে।
use serde_json::{json, Value};
use std::path::Path;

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

/// EJS <%= %> escape (ejs-utils escapeXML)
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

/// Date#toISOString
fn iso_time(v: &Value) -> String {
    let Some(ms) = date_ms(Some(v)) else { return String::new() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{sec:02}.{:03}Z", ms.rem_euclid(1000))
}
/// adminUi.relTime (page.js)

/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

/// intl.js Number#toLocaleString('en-US'|'bn-BD') (ভগ্নাংশ সর্বোচ্চ ৩ ঘর)
fn locale_num(v: Option<&Value>, en: bool) -> String {
    // numeric কলাম JSON-এ লেখা হয়ে আসে, আর JS-এ লেখার toLocaleString() লেখাটাই ফেরত দেয়
    if let Some(Value::String(s)) = v { return s.clone(); }
    locale_number(v, en)
}

/// EJS-এ Number(x).toLocaleString(...) থাকলে লেখা হলেও সংখ্যা হয়ে সাজে
fn locale_number(v: Option<&Value>, en: bool) -> String {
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
/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে

/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে
fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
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
/// JS Number(v); ঘর না থাকলে undefined → NaN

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
/// JS Number(লেখা)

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
/// JS String(obj[k]); ঘর না থাকলে "undefined", null হলে "null"

/// intl.js new Date(v).toLocaleDateString('en-US'|'bn-BD') (UTC)
fn locale_day(v: Option<&Value>, en: bool) -> String {
    let s = locale_date(v, en);
    s.split(", ").next().unwrap_or(&s).to_string()
}

fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}
/// JS String#replace(লেখা, লেখা): প্রথম মিল, $&, $$, $`, $' সহ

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
/// JS parseInt(v, 10) || 1 (ডাকার জায়গায় Math.max(1, …))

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
/// new Date(v).getTime(); v JSON-এ ISO লেখা হয়ে আসে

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
/// intl.js new Date(v).toLocaleString('en-GB') (UTC)

/// JS slice(0, 120)
/// JS slice(0, n) UTF-16 এককে
fn slice_utf16(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}
/// intl.js toLocaleString('en-US', { timeZone: 'Asia/Dhaka' })

/// JS JSON.stringify-এর সংখ্যা: NaN/Infinity হলে null, পূর্ণ হলে দশমিক ছাড়া
fn js_num_value(n: f64) -> Value {
    if !n.is_finite() { Value::Null }
    else if n == n.trunc() && n.abs() < 9.007_199_254_740_992e15 { json!(n as i64) }
    else { json!(n) }
}
/// JS JSON.stringify

fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}
/// JS === (ঘর না থাকলে undefined, null থেকে আলাদা)

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}
/// admin-layout include

fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}

/// auth-shell include: মূল locals-এর ওপর include-এর মান বসিয়ে

/// night-batch-7 পেজ — আলাদা function, নইলে render()-এর stack frame বড় হয়
#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "profile-cashback" => {
            let rb_num = |v: &Value| { let n = if truthy(v) { js_num(Some(v)) } else { 0.0 };
                if n.is_nan() { return "NaN".to_string(); }
                if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
                let s = format!("{:.2}", n.abs());
                let (whole, frac) = s.split_once('.').unwrap_or((&s, "00"));
                format!("{}{}.{frac}", if n < 0.0 { "-" } else { "" }, group_num(whole, true)) };
            let rb_by = get(get(&l, "cashback"), "byCategory").clone();
            let rb_total: f64 = ["sports", "casino", "live"].iter()
                .map(|k| { let v = js_num(get(&rb_by, k).get("amount")); if v.is_nan() { 0.0 } else { v } }).sum();
            let rb_any = ["sports", "casino", "live"].iter().any(|k| truthy(get(get(&rb_by, k), "available")));
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<link rel=\"stylesheet\" href=\"/css/reward-pages.css\">\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz56-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz56-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz56-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz56-4 { background: var(--grad-primary); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz56-5 { color: var(--text-white); font-size: 16px; font-weight: bold; margin-bottom: 4px; }\n  .dz56-6 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz56-7 { color: var(--text-muted); font-size: 13px; margin-bottom: 10px; }\n  .dz56-8 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 16px; margin-bottom: 12px; }\n  .dz56-9 { color: var(--text-main); font-size: 14px; font-weight: bold; }\n  .dz56-10 { color: #10b981; font-size: 12px; }\n  .dz56-11 { display: flex; justify-content: space-between; padding: 4px 0; }\n  .dz56-12 { color: var(--text-muted); font-size: 13px; }\n  .dz56-13 { color: var(--red-text); font-size: 13px; font-weight: bold; }\n  .dz56-14 { display: flex; justify-content: space-between; padding: 4px 0; margin-bottom: 10px; }\n  .dz56-15 { color: #10b981; font-size: 13px; font-weight: bold; }\n  .dz56-16 { width: 100%; justify-content: center; font-weight: 700; font-size: 13px; padding: 10px; }\n  .dz56-17 { color: var(--text-muted); font-size: 12px; text-align: center; }\n  .dz56-18 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 16px; margin-top: 20px; }\n  .dz56-19 { color: var(--text-main); font-size: 14px; font-weight: bold; margin-bottom: 10px; }\n  .dz56-20 { display: flex; justify-content: space-between; padding: 6px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz56-21 { color: #f59e0b; font-size: 13px; font-weight: bold; }\n  .dz56-22 { display: flex; justify-content: space-between; padding: 6px 0; }\n  .dz56-23 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  .dz56-24 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im57-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im57-2 { font-size: 40px; margin-bottom: 8px; }\n  .im57-3 { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container dz56-1 rb-wrap\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  ";
            if ((l.get("loadError").is_some()) && truthy(get(&l, "loadError"))) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(te("common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"rb-top\">\n    <a class=\"rb-back\" href=\"/profile\" aria-label=\"";
            out += &(te("back"));
            out += "\"><svg viewBox=\"0 0 24 24\" width=\"26\" height=\"26\" aria-hidden=\"true\"><path d=\"M15 4 7 12l8 8\" fill=\"none\" stroke=\"#fff\" stroke-width=\"2.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></svg></a>\n    <h1 class=\"rb-title\">";
            out += &(te("rb_title"));
            out += "</h1>\n  </div>\n\n  ";
            if truthy(get(&l, "cashback")) {
            out += "\n    <div class=\"rw-tabs rb-tabs\" role=\"tablist\">\n      <button class=\"mtab\" role=\"tab\" data-tab=\"mine\">";
            out += &(te("rb_tab_mine"));
            out += "</button>\n      <button class=\"mtab\" role=\"tab\" data-tab=\"history\">";
            out += &(te("rb_tab_history"));
            out += "</button>\n    </div>\n    ";
            out += "\n    <div class=\"mtab-panel\" data-panel=\"mine\">\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c1\">";
            out += &(te("cb_date_label"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(get(get(&l, "cashback"), "yesterday")));
            out += "</span><span class=\"rb-end rb-c6\"></span></div>\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c2\">";
            out += &(te("rb_slot"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(&json!(rb_num(get(get(&rb_by, "casino"), "amount")))));
            out += "</span><span class=\"rb-end rb-c2\"></span></div>\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c3\">";
            out += &(te("rb_live"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(&json!(rb_num(get(get(&rb_by, "live"), "amount")))));
            out += "</span><span class=\"rb-end rb-c3\"></span></div>\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c4\">";
            out += &(te("rb_poker"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(&json!(rb_num(&json!(0)))));
            out += "</span><span class=\"rb-end rb-c4\"></span></div>\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c5\">";
            out += &(te("rb_sport"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(&json!(rb_num(get(get(&rb_by, "sports"), "amount")))));
            out += "</span><span class=\"rb-end rb-c5\"></span></div>\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c6\">";
            out += &(te("rb_fish"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(&json!(rb_num(&json!(0)))));
            out += "</span><span class=\"rb-end rb-c6\"></span></div>\n    <div class=\"rb-row\"><span class=\"rb-lab rb-c7\">";
            out += &(te("cb_total_label"));
            out += "</span><span class=\"rb-val\">";
            out += &(esc(&json!(rb_num(&json!(rb_total)))));
            out += "</span><span class=\"rb-end rb-c7\"></span></div>\n    <div id=\"rb-claims\"></div>\n    ";
            for cat in ["sports", "casino", "live"] {
            let c = get(get(get(&l, "cashback"), "byCategory"), cat);
            if truthy(get(c, "available")) || truthy(get(c, "claimed")) {
            out += "\n    <div class=\"dz56-8\">\n      <div class=\"im57-3\">\n        <span class=\"dz56-9\">";
            out += &(esc(get(c, "label")));
            out += "</span>\n        ";
            if truthy(get(c, "claimed")) {
            out += "\n          <span class=\"dz56-10\">✅ ";
            out += &(te("cb_claimed"));
            out += "</span>\n        ";
            }
            out += "\n      </div>\n      <div class=\"dz56-11\">\n        <span class=\"dz56-12\">";
            out += &(te("cb_net_loss"));
            out += "</span>\n        <span class=\"dz56-13\">";
            out += &(esc(&json!(locale_number(c.get("netLoss"), (get(&l, "lang").as_str() == Some("en"))))));
            out += " ";
            out += &(te("taka"));
            out += "</span>\n      </div>\n      <div class=\"dz56-14\">\n        <span class=\"dz56-12\">";
            out += &(te("cb_cashback_5"));
            out += "</span>\n        <span class=\"dz56-15\">";
            out += &(esc(&json!(locale_number(c.get("amount"), (get(&l, "lang").as_str() == Some("en"))))));
            out += " ";
            out += &(te("taka"));
            out += "</span>\n      </div>\n      ";
            if truthy(get(c, "available")) {
            out += "\n        <form action=\"/profile/cashback/claim\" method=\"POST\">\n          <input type=\"hidden\" name=\"category\" value=\"";
            out += &(esc(&json!(cat.to_string())));
            out += "\">\n          <button type=\"submit\" class=\"btn btn-primary dz56-16\">\n            💸 ";
            out += &(esc(&json!(js_replace(&(t("cb_claim")), "{value}", &(locale_number(c.get("amount"), (get(&l, "lang").as_str() == Some("en"))))))));
            out += "\n          </button>\n        </form>\n      ";
            } else if !(truthy(get(c, "claimed"))) {
            out += "\n        <div class=\"dz56-17\">";
            out += &(te("cb_none"));
            out += "</div>\n      ";
            }
            out += "\n    </div>\n    ";
            }
            }
            out += "\n\n    </div>\n    <div class=\"mtab-panel\" data-panel=\"history\" style=\"display:none;\">\n    <!-- সাপ্তাহিক/মাসিক সামারি -->\n    <div class=\"dz56-18\">\n      <div class=\"dz56-19\">📊 ";
            out += &(te("cb_summary"));
            out += "</div>\n      <div class=\"dz56-20\">\n        <span class=\"dz56-12\">";
            out += &(te("cb_weekly_total"));
            out += "</span>\n        <span class=\"dz56-21\">";
            out += &(esc(&json!(locale_number(get(get(&l, "cashback"), "weekly").get("cashbackEarned"), (get(&l, "lang").as_str() == Some("en"))))));
            out += " ";
            out += &(te("taka"));
            out += "</span>\n      </div>\n      <div class=\"dz56-22\">\n        <span class=\"dz56-12\">";
            out += &(te("cb_monthly_total"));
            out += "</span>\n        <span class=\"dz56-21\">";
            out += &(esc(&json!(locale_number(get(get(&l, "cashback"), "monthly").get("cashbackEarned"), (get(&l, "lang").as_str() == Some("en"))))));
            out += " ";
            out += &(te("taka"));
            out += "</span>\n      </div>\n    </div>\n\n    </div>\n    ";
            if rb_any {
            out += "<a href=\"#rb-claims\" class=\"rb-claim rb-claim-on\">";
            out += &(te("rb_claim"));
            out += "</a>";
            } else {
            out += "<button type=\"button\" class=\"rb-claim\" disabled>";
            out += &(te("rb_claim"));
            out += "</button>";
            }
            out += "\n    <div class=\"rb-fabs\"><button type=\"button\" class=\"rb-x\" aria-label=\"";
            out += &(te("rm_close"));
            out += "\">×</button><button type=\"button\" class=\"rb-up\" aria-label=\"top\"><svg viewBox=\"0 0 24 24\" width=\"22\" height=\"22\"><path d=\"m6 12 6-6 6 6M6 19l6-6 6 6\" fill=\"none\" stroke=\"#fff\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/></svg></button><a class=\"rb-chest\" href=\"/promotions\" aria-label=\"";
            out += &(te("rm_tb_title"));
            out += "\"><svg viewBox=\"0 0 120 100\" width=\"64\" height=\"54\" aria-hidden=\"true\"><ellipse cx=\"60\" cy=\"90\" rx=\"52\" ry=\"8\" fill=\"#f2b705\"/><path d=\"M14 44h92v38H14z\" fill=\"#b3121d\"/><path d=\"M14 44c0-24 20-34 46-34s46 10 46 34z\" fill=\"#d7263d\"/><path d=\"M14 44h92\" stroke=\"#f2b705\" stroke-width=\"6\"/><rect x=\"52\" y=\"40\" width=\"16\" height=\"20\" rx=\"3\" fill=\"#f2b705\"/></svg></a></div>\n    <div class=\"rb-note\"><i>!</i><span>";
            out += &(te("rb_note"));
            out += "</span></div>\n    <script src=\"/js/views/profile-cashback-tabs.js\"></script>\n    <p class=\"dz56-23\">\n      ⏰ ";
            out += &(te("cb_info_daily"));
            out += "<br>\n      ";
            out += &(te("cb_info_formula"));
            out += "\n    </p>\n\n  ";
            } else {
            out += "\n    <div class=\"dz56-24\">\n      ";
            out += &(te("cb_load_error"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "profile-freebet" => {
            let all_fb = get(&l, "freebets").as_array().cloned().unwrap_or_default();
            let active_fb: Vec<Value> = all_fb.iter().filter(|f| get(f, "status").as_str() == Some("active")).cloned().collect();
            let used_fb: Vec<Value> = all_fb.iter().filter(|f| get(f, "status").as_str() != Some("active")).cloned().collect();
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz64-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz64-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz64-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz64-4 { background: linear-gradient(135deg,#10b981,#059669); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz64-5 { color: var(--text-main); font-size: 16px; font-weight: bold; margin-bottom: 4px; }\n  .dz64-6 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz64-7 { background: rgba(245,158,11,0.08); border: 1px solid rgba(245,158,11,0.3); border-radius: 14px; padding: 16px; margin-bottom: 16px; }\n  .dz64-8 { color: #f59e0b; font-weight: bold; font-size: 13px; margin-bottom: 8px; }\n  .dz64-9 { color: var(--text-muted); font-size: 12px; line-height: 1.7; }\n  .dz64-10 { background: rgba(16,185,129,0.1); border: 1px solid #10b981; border-radius: 14px; padding: 16px; margin-bottom: 12px; display: flex; justify-content: space-between; align-items: center; }\n  .dz64-11 { color: var(--text-muted); font-size: 11px; margin-top: 2px; }\n  .dz64-12 { margin: 0; }\n  .dz64-13 { background: #10b981; color: #fff; border: none; border-radius: 8px; padding: 8px 18px; font-size: 13px; font-weight: bold; cursor: pointer; }\n  .dz64-14 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); margin-bottom: 16px; }\n  .dz64-15 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; }\n  .dz64-16 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz64-17 { display: flex; justify-content: space-between; align-items: center; padding: 10px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz64-18 { color: var(--text-muted); font-size: 13px; }\n  .dz64-19 { color: var(--text-muted); font-size: 11px; }\n  .dz64-20 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im65-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im65-2 { font-size: 40px; margin-bottom: 8px; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container dz64-1\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  ";
            if ((l.get("loadError").is_some()) && truthy(get(&l, "loadError"))) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(te("common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im65-1\">\n    <a class=\"dz64-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz64-3\">🎁 ";
            out += &(te("fb_title"));
            out += "</h1>\n  </div>\n\n  <div class=\"dz64-4\">\n    <div class=\"im65-2\">🎁</div>\n    <div class=\"dz64-5\">";
            out += &(te("fb_coins"));
            out += "</div>\n    <div class=\"dz64-6\">";
            out += &(te("fb_sub"));
            out += "</div>\n  </div>\n\n  <!-- কনভার্সন রুলস -->\n  <div class=\"dz64-7\">\n    <div class=\"dz64-8\">📋 ";
            out += &(te("fb_rules_heading"));
            out += "</div>\n    <div class=\"dz64-9\">\n      • ";
            out += &(te("fb_rule_1"));
            out += "<br>\n      • ";
            out += &(te("fb_rule_2"));
            out += "<br>\n      • ";
            out += &(te("fb_rule_3"));
            out += "<br>\n      • ";
            out += &(te("fb_rule_4"));
            out += "\n    </div>\n  </div>\n\n  ";
            out += "\n\n  ";
            if (active_fb.len() as f64 > 0.0) {
            out += "\n    ";
            for f in &active_fb.clone() { let f = f;
            out += "\n      <div class=\"dz64-10\">\n        <div>\n          <div class=\"dz64-3\">🎁 ";
            out += &(esc(&json!(js_replace(&(t("fb_amount_coins")), "{value}", &(text(get(f, "amount")))))));
            out += "</div>\n          <div class=\"dz64-11\">";
            out += &(esc(&json!(locale_day(f.get("created_at"), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</div>\n        </div>\n        <form class=\"dz64-12\" action=\"/profile/freebet/claim/";
            out += &(esc(get(f, "id")));
            out += "\" method=\"POST\">\n          <button class=\"dz64-13\" type=\"submit\">\n            ";
            out += &(te("fb_claim"));
            out += "\n          </button>\n        </form>\n      </div>\n    ";
            }
            out += "\n  ";
            } else {
            out += "\n    <div class=\"dz64-14\">\n      ";
            out += &(te("fb_none"));
            out += "<br>";
            out += &(te("fb_none_sub"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  ";
            if (used_fb.len() as f64 > 0.0) {
            out += "\n    <div class=\"dz64-15\">\n      <div class=\"dz64-16\">📜 ";
            out += &(te("fb_used_heading"));
            out += "</div>\n      ";
            for f in &used_fb.clone() { let f = f;
            out += "\n        <div class=\"dz64-17\">\n          <div class=\"dz64-18\">";
            out += &(esc(&json!(js_replace(&(t("fb_amount_coins")), "{value}", &(text(get(f, "amount")))))));
            out += "</div>\n          <span class=\"dz64-19\">✅ ";
            out += &(te("fb_used"));
            out += "</span>\n        </div>\n      ";
            }
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <p class=\"dz64-20\">\n    ";
            out += &(te("fb_info_1"));
            out += "<br>\n    ";
            out += &(te("fb_info_2"));
            out += "\n  </p>\n\n</div>\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "profile-index" => {
            let cl = { let v = get(&l, "communityLinks"); if truthy(v) { v.clone() } else { json!({}) } };
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Profile — রেফারেন্স লেআউট, সাইটের আগের ডার্ক-গ্রিন/গোল্ড রঙেই।\n     style.css-এর `body:not(.light-mode) * { color:#fff !important }` হারাতে\n     গোল্ড/ম্যুটেড রঙ `body .pf2 …` + !important দিয়ে বসানো। */\n  .pf2 { padding:0 15px 110px; }\n  .pf2-bar { height:54px; display:flex; align-items:center; justify-content:center; position:relative; margin:0 -15px 10px; }\n  .pf2-back { position:absolute; left:10px; top:50%; transform:translateY(-50%); width:36px; height:36px; display:flex; align-items:center; justify-content:center; text-decoration:none; font-size:19px; }\n  .pf2-bar-title { font-size:17px; font-weight:700; }\n  .pf2-card { background:linear-gradient(160deg,#003615,#001f0a 65%); border-radius:26px; padding:20px 18px 18px; position:relative; overflow:hidden; border:1px solid rgba(245,158,11,0.25); box-shadow:0 10px 30px rgba(0,0,0,0.5); }\n  .pf2-card::after { content:\"\"; position:absolute; top:-60px; right:-60px; width:170px; height:170px; background:radial-gradient(circle,rgba(212,167,44,0.55) 0%,rgba(212,167,44,0.18) 55%,transparent 75%); border-radius:50%; pointer-events:none; }\n  .pf2-top { display:flex; align-items:center; gap:14px; position:relative; z-index:1; }\n  .pf2-avatar-wrap { position:relative; flex:0 0 auto; }\n  .pf2-avatar { width:78px; height:78px; border-radius:50%; background:var(--grad-gold); background-size:cover; background-position:center; display:flex; align-items:center; justify-content:center; font-size:30px; font-weight:800; border:3px solid rgba(255,255,255,0.85); box-shadow:0 4px 16px rgba(0,0,0,0.5); cursor:pointer; }\n  .pf2-cam { position:absolute; right:-3px; bottom:-3px; width:26px; height:26px; border-radius:50%; background:var(--grad-gold); border:2px solid #002d0b; display:flex; align-items:center; justify-content:center; font-size:12px; cursor:pointer; box-shadow:0 2px 8px rgba(0,0,0,0.4); }\n  .pf2-info { flex:1; min-width:0; display:flex; flex-direction:column; gap:6px; }\n  .pf2-vip { align-self:flex-start; text-decoration:none; display:inline-flex; }\n  .pf2-vip span { background:var(--grad-gold); font-size:11px; font-weight:900; padding:3px 14px; border-radius:20px; text-transform:uppercase; box-shadow:0 2px 8px rgba(212,167,44,0.35); }\n  .pf2-name-row { display:flex; align-items:center; gap:6px; min-width:0; flex-wrap:wrap; }\n  .pf2-name { font-size:19px; font-weight:800; letter-spacing:.5px; overflow-wrap:anywhere; line-height:1.2; }\n  .pf2-icon-btn { background:rgba(255,255,255,0.08); border:none; width:22px; height:22px; border-radius:6px; cursor:pointer; flex:0 0 auto; display:inline-flex; align-items:center; justify-content:center; font-size:10px; padding:0; }\n  .pf2-meta { display:flex; align-items:center; gap:6px; font-size:12px; flex-wrap:wrap; }\n  .pf2-progress { display:flex; align-items:center; gap:8px; margin-top:2px; }\n  .pf2-track { flex:1; height:6px; background:rgba(255,255,255,0.1); border-radius:10px; overflow:hidden; }\n  .pf2-fill { height:100%; background:var(--grad-gold); border-radius:10px; }\n  .pf2-pts { font-family:'Teko',sans-serif; font-size:12px; }\n  .pf2-wallet { margin-top:18px; background:rgba(0,0,0,0.32); border-radius:18px; padding:14px 16px 16px; border:1px solid rgba(255,255,255,0.06); backdrop-filter:blur(5px); position:relative; z-index:1; }\n  .pf2-balance { display:flex; align-items:center; justify-content:space-between; }\n  .pf2-balance-label { font-size:11px; text-transform:uppercase; letter-spacing:1px; }\n  .pf2-balance-row { display:flex; align-items:center; gap:8px; }\n  .pf2-amount { font-size:32px; font-weight:800; font-family:'Teko',sans-serif; line-height:1.2; }\n  .pf2-refresh { background:rgba(255,255,255,0.06); border:none; cursor:pointer; border-radius:50%; width:26px; height:26px; display:flex; align-items:center; justify-content:center; font-size:12px; padding:0; }\n  .pf2-last { font-size:10px; }\n  .pf2-hist { background:rgba(245,158,11,0.12); width:38px; height:38px; border-radius:50%; display:flex; align-items:center; justify-content:center; text-decoration:none; flex:0 0 auto; }\n  .pf2-actions { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:10px; margin-top:14px; }\n  .pf2-act { height:44px; border-radius:22px; display:flex; align-items:center; justify-content:center; gap:6px; text-decoration:none; font-size:13px; font-weight:800; white-space:nowrap; }\n  .pf2-act-1 { background:var(--grad-gold); box-shadow:0 4px 14px rgba(212,167,44,0.3); }\n  .pf2-act-2 { background:rgba(255,255,255,0.07); border:1px solid rgba(245,158,11,0.3); }\n  .pf2-act-3 { background:rgba(255,255,255,0.07); border:1px solid rgba(255,255,255,0.12); }\n  .pf2-section { margin-top:22px; background:#10291D; border:1px solid #1E4633; border-radius:20px; padding:18px 14px 20px; }\n  .pf2-section-head { display:flex; align-items:center; gap:10px; margin-bottom:16px; }\n  .pf2-section-chip { background:rgba(255,255,255,0.08); border-radius:14px; padding:4px 14px; font-size:13px; font-weight:700; white-space:nowrap; }\n  .pf2-section-line { flex:1; height:1px; background:#1E4633; }\n  .pf2-foot { text-align:center; margin-top:26px; font-size:12px; }\n  .pf2-foot div + div { font-size:11px; margin-top:5px; }\n  .rs2-41.rs2-41.rs2-41 { position:fixed; bottom:90px; left:50%; transform:translateX(-50%) translateY(20px); opacity:0; transition:0.3s; background:#000; color:#fff; padding:10px 18px; border-radius:20px; font-size:13px; z-index:999; pointer-events:none; }\n  .rs2-42.rs2-42.rs2-42 { background:var(--bg-card, #10251a); border-radius:20px; padding:20px; max-width:360px; width:100%; border:1px solid rgba(245,158,11,0.3); }\n  .rs2-43.rs2-43.rs2-43 { display:flex; justify-content:space-between; align-items:center; margin-bottom:14px; }\n  .rs2-44.rs2-44.rs2-44 { color:#fff; font-weight:800; }\n  .rs2-45.rs2-45.rs2-45 { color:#fff; cursor:pointer; font-size:18px; }\n  .rs2-46.rs2-46.rs2-46 { display:grid; grid-template-columns:repeat(4,1fr); gap:10px; }\n\n  /* রঙ — আগের ডিজাইনের মতোই */\n  body .pf2 .pf2-avatar { color:#000 !important; -webkit-text-fill-color:#000 !important; }\n  body .pf2 .pf2-cam, body .pf2 .pf2-cam * { color:#000 !important; -webkit-text-fill-color:#000 !important; }\n  body .pf2 .pf2-vip span { color:#1a1400 !important; -webkit-text-fill-color:#1a1400 !important; }\n  body .pf2 .pf2-icon-btn, body .pf2 .pf2-icon-btn i, body .pf2 .pf2-refresh, body .pf2 .pf2-refresh i, body .pf2 .pf2-hist i, body .pf2 .pf2-pts { color:var(--gold) !important; -webkit-text-fill-color:var(--gold) !important; }\n  body .pf2 .pf2-meta, body .pf2 .pf2-meta span { color:rgba(255,255,255,0.55) !important; -webkit-text-fill-color:rgba(255,255,255,0.55) !important; }\n  body .pf2 .pf2-balance-label { color:rgba(255,255,255,0.5) !important; -webkit-text-fill-color:rgba(255,255,255,0.5) !important; }\n  body .pf2 .pf2-amount { color:var(--gold) !important; -webkit-text-fill-color:var(--gold) !important; }\n  body .pf2 .pf2-last { color:var(--text-muted) !important; -webkit-text-fill-color:var(--text-muted) !important; }\n  body .pf2 .pf2-act-1, body .pf2 .pf2-act-1 * { color:#1a1400 !important; -webkit-text-fill-color:#1a1400 !important; }\n  body .pf2 .pf2-act-2, body .pf2 .pf2-act-2 * { color:var(--gold) !important; -webkit-text-fill-color:var(--gold) !important; }\n  body .pf2 .pf2-section-chip { color:#8FA396 !important; -webkit-text-fill-color:#8FA396 !important; }\n  body .pf2 .pf2-foot, body .pf2 .pf2-foot * { color:var(--text-muted) !important; -webkit-text-fill-color:var(--text-muted) !important; }\n</style>\n\n<div class=\"pf2\">\n  <div class=\"pf2-bar\">\n    <a class=\"pf2-back\" href=\"/\" data-pf-back=\"1\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("back"); if v == "back" { "Back".to_string() } else { v } }))));
            out += "\"><i class=\"fas fa-chevron-left\"></i></a>\n    <span class=\"pf2-bar-title\">";
            out += &(te("pf2_my_account"));
            out += "</span>\n  </div>\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  <div class=\"pf2-card\">\n    <div class=\"pf2-top\">\n      <div class=\"pf2-avatar-wrap\">\n        <div id=\"avatarCircle\" class=\"pf2-avatar\" data-profile-action=\"avatar-open\" style=\"background-image: ";
            out += &(esc(&json!(if truthy(get(get(&l, "user"), "avatar")) { format!("{}{}{}", "url('".to_string(), text(get(get(&l, "user"), "avatar")), "')".to_string()) } else { "none".to_string() })));
            out += ";\">\n          ";
            if !(truthy(get(get(&l, "user"), "avatar"))) {
            out += &(esc(&json!(((text(get(get(&l, "user"), "username"))).chars().next().map(|c| c.to_string()).unwrap_or_default()).to_uppercase())));
            }
            out += "\n        </div>\n        <div class=\"pf2-cam\" data-profile-action=\"avatar-open\"><i class=\"fas fa-camera\"></i></div>\n      </div>\n\n      <div class=\"pf2-info\">\n        <a href=\"/profile/vip\" class=\"pf-vip-badge-sm pf2-vip\" data-pm=\"vip\"><span>VIP";
            out += &(esc(&json!(or(get(get(&l, "user"), "vip_level"), "0"))));
            out += "</span></a>\n        <div class=\"pf2-name-row\">\n          <span class=\"pf2-name\" id=\"usernameText\">";
            out += &(esc(get(get(&l, "user"), "username")));
            out += "</span>\n          <button class=\"pf2-icon-btn\" type=\"button\" data-profile-action=\"copy-username\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("copy_username"); if v == "copy_username" { "Copy username".to_string() } else { v } }))));
            out += "\"><i class=\"fas fa-copy\"></i></button>\n          <button class=\"pf2-icon-btn\" type=\"button\" data-profile-action=\"copy-profile-url\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("copy_profile_url"); if v == "copy_profile_url" { "Copy profile link".to_string() } else { v } }))));
            out += "\" title=\"";
            out += &(esc(&json!(({ let v = t("shr_copy_link"); if v == "shr_copy_link" { "Copy link".to_string() } else { v } }))));
            out += "\"><i class=\"fas fa-link\"></i></button>\n          <button class=\"pf2-icon-btn\" type=\"button\" data-profile-action=\"share-profile-url\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("share_profile"); if v == "share_profile" { "Share profile".to_string() } else { v } }))));
            out += "\" title=\"";
            out += &(esc(&json!(({ let v = t("share"); if v == "share" { "Share".to_string() } else { v } }))));
            out += "\"><i class=\"fas fa-share-alt\"></i></button>\n        </div>\n        <div class=\"pf2-meta\">\n          <span>ID: ";
            out += &(esc(&json!(num_str((100000.0 + js_num(Some(get(get(&l, "user"), "id"))))))));
            out += "</span>\n          <button class=\"pf2-icon-btn\" type=\"button\" data-profile-action=\"copy-uid\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("copy_uid"); if v == "copy_uid" { "Copy ID".to_string() } else { v } }))));
            out += "\"><i class=\"fas fa-copy\"></i></button>\n          ";
            if truthy(get(get(&l, "user"), "created_at")) {
            out += "<span>· ";
            out += &(te("pf2_joined"));
            out += " ";
            out += &(esc(&json!(slice_utf16(&(iso_time(get(get(&l, "user"), "created_at"))), 10))));
            out += "</span>";
            }
            out += "\n        </div>\n        <div style=\"display:none;\"><span id=\"profileUrlText\">";
            out += &(esc(get(&l, "baseUrl")));
            out += "/profile</span></div>\n        <div class=\"pf2-progress\">\n          <div class=\"pf2-track\"><div class=\"pf2-fill\" style=\"width: ";
            out += &(esc(&json!(num_str(((js_num(Some(get(get(&l, "user"), "total_points"))) % 1000.0) / 10.0)))));
            out += "%;\"></div></div>\n          <span class=\"pf2-pts\">";
            out += &(esc(&json!(num_str((js_num(Some(get(get(&l, "user"), "total_points"))) % 1000.0)))));
            out += "/1000</span>\n        </div>\n      </div>\n    </div>\n\n    <div class=\"pf2-wallet\">\n    <div class=\"pf2-balance\">\n      <div>\n        <div class=\"pf2-balance-label\">";
            out += &(te("total_balance"));
            out += "</div>\n        <div class=\"pf2-balance-row\">\n          <div class=\"pf2-amount\" id=\"balanceText\">৳ ";
            out += &(esc(&json!(locale_num(get(&l, "user").get("coins"), !((get(&l, "lang").as_str() == Some("bn")))))));
            out += "</div>\n          <button class=\"pf2-refresh\" type=\"button\" data-profile-action=\"refresh-balance\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("refresh_balance"); if v == "refresh_balance" { "Refresh balance".to_string() } else { v } }))));
            out += "\"><i id=\"refreshIcon\" class=\"fas fa-sync-alt\"></i></button>\n        </div>\n        <div class=\"pf2-last\" id=\"lastUpdatedText\"></div>\n      </div>\n      <a class=\"pf2-hist\" href=\"/profile/transactions\" aria-label=\"";
            out += &(esc(&json!(({ let v = t("transactions"); if v == "transactions" { "History".to_string() } else { v } }))));
            out += "\"><i class=\"fas fa-history\"></i></a>\n    </div>\n\n    <div class=\"pf2-actions\">\n      <a class=\"pf2-act pf2-act-1\" href=\"/payment/deposit\"><i class=\"fas fa-plus-circle\"></i>";
            out += &(te("deposit"));
            out += "</a>\n      <a class=\"pf2-act pf2-act-2\" href=\"/payment/withdraw\"><i class=\"fas fa-hand-holding-usd\"></i>";
            out += &(te("withdraw"));
            out += "</a>\n      <a class=\"pf2-act pf2-act-3\" href=\"/profile/cards\" data-pm=\"cards\"><i class=\"fas fa-credit-card\"></i>";
            out += &(te("pf2_my_cards"));
            out += "</a>\n    </div>\n    </div>\n\n  </div>\n\n  <!-- Member Center: flat grid, every feature is one tap away -->\n  <div class=\"pf2-section\">\n    <div class=\"pf2-section-head\"><span class=\"pf2-section-chip\">";
            out += &(te("member_center"));
            out += "</span><span class=\"pf2-section-line\"></span></div>\n\n    <div class=\"mc-flat-grid\">\n\n      <a href=\"/profile/rewards\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\">\n          <i class=\"fas fa-trophy\"></i>\n          <span class=\"mc-tile-star\"><i class=\"fas fa-star\"></i></span>\n          <span class=\"mc-tile-badge\" data-badge=\"reward\" style=\"display:none;\"></span>\n          <span class=\"mc-tile-badge mc-tile-badge-claim\" data-reward-total style=\"display:none;\"></span>\n        </div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_my_rewards"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/history\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-clipboard-list\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_bet_history"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/stats\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-shuffle\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_profit_loss"));
            out += "</span>\n      </a>\n\n      <a href=\"/payment/history?type=deposit\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-file-arrow-up\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_deposit_records"));
            out += "</span>\n      </a>\n\n      <a href=\"/payment/history?type=withdraw\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-file-arrow-down\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_withdraw_records"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/transactions\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-clock-rotate-left\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_transaction_history"));
            out += "</span>\n      </a>\n\n      <!-- আমার অ্যাকাউন্ট: /profile/security{/:tab}-এর 'personal' ট্যাব\n           (views/profile/security.ejs, activeTab==='personal') ইউজারনেম,\n           পূর্ণ নাম, ফোন নম্বর দেখায় ও POST /profile/update-personal দিয়ে\n           এডিট করা যায় — এটাই আসল \"personal account info\" পেজ। আগে এটা\n           নিজের /profile পেজেই (প্রোফাইল হোম) পয়েন্ট করত, যা ভুল ছিল। -->\n      <a href=\"/profile/security/personal\" class=\"mc-tile\" data-pm=\"security-personal\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-user\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_my_account"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/security\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-user-shield\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_security_center"));
            out += "</span>\n        <span class=\"mc-tile-sublabel\">";
            out += &(te("pf2_security_sub"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/referral\" class=\"mc-tile\" data-pm=\"referral\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-user-plus\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_invite_friends"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/missions\" class=\"mc-tile\" data-rm2=\"missions\">\n        <div class=\"mc-tile-icon\">\n          <i class=\"fas fa-gift\"></i>\n          <span class=\"mc-tile-badge\" data-badge=\"mission\" style=\"display:none;\"></span>\n        </div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_missions"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/cashback\" class=\"mc-tile\" data-rm2=\"cashback\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-coins\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_rebate"));
            out += "</span>\n      </a>\n\n      <a href=\"/notifications\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\">\n          <i class=\"fas fa-at\"></i>\n          <span class=\"mc-tile-badge\" data-badge=\"message\" style=\"display:none;\"></span>\n        </div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_mail"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/feedback\" class=\"mc-tile\" data-pm=\"feedback\">\n        <div class=\"mc-tile-icon\">\n          <i class=\"fas fa-comment-alt\"></i>\n          <span class=\"mc-tile-star\"><i class=\"fas fa-star\"></i></span>\n        </div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_feedback"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/app-download\" class=\"mc-tile\" data-pm=\"app-download\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-mobile-screen-button\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_app_download"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/chat\" class=\"mc-tile\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-headset\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_customer_service"));
            out += "</span>\n      </a>\n\n      <a href=\"/help-center\" class=\"mc-tile\" data-pm=\"support\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-question-circle\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_help_center"));
            out += "</span>\n      </a>\n\n      <!-- অফিসিয়াল টেলিগ্রাম চ্যানেল ও ফেসবুক গ্রুপ — লিংক utils/communityLinks.js থেকে -->\n      ";
            out += "\n      ";
            if truthy(get(&cl, "telegram")) {
            out += "\n      <a href=\"";
            out += &(esc(get(&cl, "telegram")));
            out += "\" class=\"mc-tile\" target=\"_blank\" rel=\"noopener noreferrer\">\n        <div class=\"mc-tile-icon mc-tile-icon-telegram\"><i class=\"fab fa-telegram-plane\" aria-hidden=\"true\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("community_telegram"));
            out += "</span>\n      </a>\n      ";
            }
            out += "\n      ";
            if truthy(get(&cl, "facebook")) {
            out += "\n      <a href=\"";
            out += &(esc(get(&cl, "facebook")));
            out += "\" class=\"mc-tile\" target=\"_blank\" rel=\"noopener noreferrer\">\n        <div class=\"mc-tile-icon mc-tile-icon-facebook\"><i class=\"fab fa-facebook-f\" aria-hidden=\"true\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("community_facebook"));
            out += "</span>\n      </a>\n      ";
            }
            out += "\n\n      <!-- Lucky Wheel, Badges, Loyalty, Daily Streak, Free Bet, Periodic Reward,\n           Contest — মেম্বার সেন্টারের ফ্ল্যাট গ্রিড থেকে সরিয়ে \"Reward Center\"\n           পেজেই (views/profile/rewards.ejs, href=\"/profile/rewards\" — টাইল\n           তালিকায় সবার প্রথমে) নেস্ট করা হয়েছে, যেহেতু ওটাই \"Daily Reward\"\n           সেকশন। -->\n\n      <a href=\"/profile/share\" class=\"mc-tile\" data-pm=\"share\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-share-alt\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_share"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/responsible\" class=\"mc-tile\" data-pm=\"responsible\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-hand-holding-heart\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("pf2_responsible_gaming"));
            out += "</span>\n      </a>\n\n      <a href=\"/profile/vip\" class=\"mc-tile\" data-pm=\"vip\">\n        <div class=\"mc-tile-icon\"><i class=\"fas fa-crown\"></i></div>\n        <span class=\"mc-tile-label\">VIP</span>\n      </a>\n\n      <a href=\"/logout\" class=\"mc-tile\" data-confirm=\"";
            out += &(te("auth_logout_confirm_body"));
            out += "\" data-confirm-danger data-confirm-ok=\"";
            out += &(te("auth_logout_confirm_button"));
            out += "\">\n        <div class=\"mc-tile-icon mc-tile-icon-danger\"><i class=\"fas fa-right-from-bracket\"></i></div>\n        <span class=\"mc-tile-label\">";
            out += &(te("logout"));
            out += "</span>\n      </a>\n\n    </div>\n  </div>\n\n  <div class=\"pf2-foot\">\n    <div>";
            out += &(te("version"));
            out += " 2.1.0</div>\n    <div>© ";
            out += &(esc(&json!(ymd_hms(now_ms() as i64).0.to_string())));
            out += " ";
            out += &(esc(get(&l, "siteName")));
            out += " Gaming</div>\n  </div>\n\n</div>\n\n<script nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  document.addEventListener('DOMContentLoaded', function () {\n    var editBtn = document.getElementById('avatarEditBtn');\n    var fileInput = document.getElementById('avatarInput');\n    var form = document.getElementById('avatarForm');\n    if (!editBtn || !fileInput || !form) return;\n    editBtn.addEventListener('click', function () { fileInput.click(); });\n    fileInput.addEventListener('change', function () {\n      if (fileInput.files && fileInput.files.length > 0) form.submit();\n    });\n  });\n</script>\n<div class=\"rs2-41\" id=\"copyToast\"></div>\n<script type=\"application/json\" id=\"profileConfig\">";
            out += &(json_safe(json!({"uid": js_num_value((100000.0 + js_num(Some(get(get(&l, "user"), "id"))))), "siteName": get(&l, "siteName").clone(), "locale": json!(if (get(&l, "lang").as_str() == Some("bn")) { "bn-BD".to_string() } else { "en-US".to_string() })})));
            out += "</script>\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n.mc-flat-grid{display:grid;grid-template-columns:repeat(4,1fr);gap:20px 8px;align-items:start;justify-items:center}\n@media (max-width:339px){.mc-flat-grid{grid-template-columns:repeat(3,1fr)}}\n@media (min-width:768px){.mc-flat-grid{grid-template-columns:repeat(6,1fr)}}\n.mc-tile{min-height:64px;display:flex;flex-direction:column;align-items:center;justify-content:flex-start;gap:8px;text-decoration:none;width:100%;min-width:0;align-self:start}\n.mc-tile-label{color:#F2F5F3;font-size:12px;font-weight:700;line-height:1.25;text-align:center;overflow-wrap:anywhere;width:100%;min-height:calc(1.25em * 2);display:block}\n.mc-tile-sublabel{display:none}\n.mc-tile-icon{flex:0 0 62px;width:62px;height:62px;border-radius:50%;background:linear-gradient(145deg,#008F5A 0%,#006A4E 100%);border:2px solid #34d399;display:flex;align-items:center;justify-content:center;font-size:25px;color:#ffffff;position:relative;box-shadow:0 4px 12px rgba(0,0,0,0.45)}\n.mc-tile-icon i,.mc-tile-icon i::before{color:#ffffff !important;-webkit-text-fill-color:#ffffff !important;opacity:1 !important;filter:drop-shadow(0 0 4px rgba(16,185,129,0.65))}\n.mc-tile-icon-danger{background:linear-gradient(145deg,#D62828 0%,#8f1a1a 100%);border-color:#F26B6B;box-shadow:0 4px 12px rgba(214,40,40,0.35)}\n.mc-tile-icon-danger i,.mc-tile-icon-danger i::before{filter:drop-shadow(0 0 4px rgba(242,107,107,0.65))}\n.mc-tile-icon-telegram{background:linear-gradient(145deg,#2AABEE 0%,#1E88C7 100%);border-color:#7FD0F7;box-shadow:0 4px 12px rgba(42,171,238,0.35)}\n.mc-tile-icon-facebook{background:linear-gradient(145deg,#1877F2 0%,#0E5BC4 100%);border-color:#7FB0F7;box-shadow:0 4px 12px rgba(24,119,242,0.35)}\n.mc-tile-icon-telegram i,.mc-tile-icon-telegram i::before,.mc-tile-icon-facebook i,.mc-tile-icon-facebook i::before{filter:none}\n.mc-tile-star{position:absolute;top:-3px;right:3px;color:#FFD54A;font-size:12px;text-shadow:0 0 3px rgba(0,0,0,0.6)}\n.mc-tile-star i,.mc-tile-star i::before{filter:none !important;color:#FFD54A !important;-webkit-text-fill-color:#FFD54A !important}\nbody:not(.light-mode) .pf2 .mc-tile .mc-tile-label{color:#F2F5F3 !important;-webkit-text-fill-color:#F2F5F3 !important}\nbody:not(.light-mode) .pf2 .mc-tile .mc-tile-icon i{color:#ffffff !important;-webkit-text-fill-color:#ffffff !important}\nbody:not(.light-mode) .pf2 .mc-tile .mc-tile-star i{color:#FFD54A !important;-webkit-text-fill-color:#FFD54A !important}\n/* মেম্বার সেন্টার আইকন ব্যাজ — public/js/badges-realtime.js এইগুলোর টেক্সট/দৃশ্যমানতা নিয়ন্ত্রণ করে */\n.mc-tile-badge-claim{right:auto;left:-4px}\n.mc-tile-badge{position:absolute;top:-4px;right:-4px;min-width:18px;height:18px;padding:0 4px;border-radius:10px;background:#e53935;color:#fff;font-size:10px;font-weight:800;line-height:18px;text-align:center;border:2px solid #fff;box-shadow:0 0 6px rgba(229,57,53,0.6)}\n</style>\n<link rel=\"stylesheet\" href=\"/css/modal-unify.css?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\">\n\n<div id=\"avatarModal\" class=\"pu-overlay\" style=\"display:none; position:fixed; inset:0; background:rgba(0,0,0,0.75); z-index:200; align-items:center; justify-content:center; padding:20px;\">\n  <div class=\"rs2-42 pu-card\">\n    <div class=\"rs2-43 pu-head\">\n      <span class=\"rs2-44 pu-title\">";
            out += &(te("pf2_choose_avatar"));
            out += "</span>\n      <span class=\"rs2-45 pu-close\" data-profile-action=\"avatar-close\">&times;</span>\n    </div>\n    <div class=\"rs2-46 pu-grid\" id=\"avatarGrid\"></div>\n  </div>\n</div>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n";
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "partials-floating-promo", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "reward-modal-assets", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "profile-modal-assets", json!({})));
            out += "\n<script src=\"/js/profile-index.js\"></script>\n";
            out
        }
        "profile-responsible" => {
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz63-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz63-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz63-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz63-4 { background: var(--grad-secondary); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz63-5 { color: var(--text-white); font-size: 16px; font-weight: bold; margin-bottom: 4px; }\n  .dz63-6 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz63-7 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 20px; margin-bottom: 16px; }\n  .dz63-8 { color: var(--text-main); font-weight: bold; margin-bottom: 6px; }\n  .dz63-9 { color: var(--text-muted); font-size: 12px; margin-bottom: 12px; }\n  .dz63-10 { background: rgba(16,185,129,0.1); border: 1px solid #10b981; border-radius: 8px; padding: 10px; margin-bottom: 12px; color: #10b981; font-size: 13px; }\n  .dz63-11 { width: 100%; background: var(--bg-surface-elevated); border: 1px solid var(--border-glass); color: var(--text-main); padding: 12px; border-radius: 8px; margin-bottom: 10px; }\n  .dz63-12 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 20px; }\n  .dz63-13 { background: rgba(239,68,68,0.1); border: 1px solid #ef4444; border-radius: 8px; padding: 10px; color: var(--red-text); font-size: 13px; }\n  .dz63-14 { width: 100%; justify-content: center; background: rgba(239,68,68,0.15); color: var(--red-text); border: 1px solid #ef4444; }\n  .dz63-15 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im64-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im64-2 { font-size: 40px; margin-bottom: 8px; }\n  .im64-3 { width: 100%; justify-content: center; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container dz63-1\">\n  ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n  <div class=\"im64-1\">\n    <a class=\"dz63-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz63-3\">🛡️ ";
            out += &(te("rg_title"));
            out += "</h1>\n  </div>\n\n  ";
            if ((l.get("loadError").is_some()) && truthy(get(&l, "loadError"))) {
            out += "\n    <!-- আপনার বর্তমান সীমা/self-exclusion অবস্থা লোড করা যায়নি — নিচের ফর্মগুলো\n         \"কোনো সীমা নেই\"-এর বদলে \"জানা যায়নি\" ধরে নিতে হবে, নাহলে ইউজার ভাবতে\n         পারেন তার আগের self-exclusion উঠে গেছে। -->\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(te("common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <!-- ব্যানার -->\n  <div class=\"dz63-4\">\n    <div class=\"im64-2\">🛡️</div>\n    <div class=\"dz63-5\">";
            out += &(te("rg_hero_title"));
            out += "</div>\n    <div class=\"dz63-6\">";
            out += &(te("rg_hero_sub"));
            out += "</div>\n  </div>\n\n  <!-- দৈনিক ডিপোজিট সীমা -->\n  <div class=\"dz63-7\">\n    <div class=\"dz63-8\">💰 ";
            out += &(te("rg_deposit_limit"));
            out += "</div>\n    <div class=\"dz63-9\">\n      ";
            out += &(te("rg_deposit_limit_desc"));
            out += "\n    </div>\n    ";
            if (truthy(get(&l, "rg")) && truthy(get(get(&l, "rg"), "daily_deposit_limit"))) {
            out += "\n      <div class=\"dz63-10\">\n        ";
            out += &(js_replace(&(t("rg_current_limit")), "{value}", &(format!("{}{}{}", "<strong>".to_string(), locale_number(get(&l, "rg").get("daily_deposit_limit"), (get(&l, "lang").as_str() == Some("en"))), "</strong>".to_string()))));
            out += "\n      </div>\n    ";
            }
            out += "\n    <form action=\"/profile/responsible/deposit-limit\" method=\"POST\">\n      <input class=\"dz63-11\" type=\"number\" name=\"limit\" placeholder=\"";
            out += &(te("rg_limit_placeholder"));
            out += "\" min=\"0\">\n      <button type=\"submit\" class=\"btn btn-primary im64-3\">";
            out += &(te("rg_set_limit"));
            out += "</button>\n    </form>\n  </div>\n\n  <!-- সেল্ফ এক্সক্লুশন -->\n  <div class=\"dz63-12\">\n    <div class=\"dz63-8\">⏸️ ";
            out += &(te("rg_self_exclusion"));
            out += "</div>\n    <div class=\"dz63-9\">\n      ";
            out += &(te("rg_self_exclusion_desc"));
            out += "\n    </div>\n    ";
            if ((truthy(get(&l, "rg")) && truthy(get(get(&l, "rg"), "self_exclude_until"))) && (date_ms(get(&l, "rg").get("self_exclude_until")).unwrap_or(i64::MIN) as f64 > now_ms())) {
            out += "\n      <div class=\"dz63-13\">\n        ";
            out += &(esc(&json!(js_replace(&(t("rg_excluded_until")), "{date}", &(locale_day(get(&l, "rg").get("self_exclude_until"), (get(&l, "lang").as_str() == Some("en"))))))));
            out += "\n      </div>\n    ";
            } else {
            out += "\n      <form action=\"/profile/responsible/self-exclude\" method=\"POST\" data-confirm=\"";
            out += &(te("rg_confirm"));
            out += "\" data-confirm-danger>\n        <select class=\"dz63-11\" name=\"days\">\n          <option value=\"1\">";
            out += &(te("rg_days_1"));
            out += "</option>\n          <option value=\"7\">";
            out += &(te("rg_days_7"));
            out += "</option>\n          <option value=\"30\">";
            out += &(te("rg_days_30"));
            out += "</option>\n          <option value=\"90\">";
            out += &(te("rg_days_90"));
            out += "</option>\n        </select>\n        <button type=\"submit\" class=\"btn dz63-14\">\n          ";
            out += &(te("rg_take_break"));
            out += "\n        </button>\n      </form>\n    ";
            }
            out += "\n  </div>\n\n  <p class=\"dz63-15\">\n    ";
            out += &(te("rg_footer_warning"));
            out += "<br>\n    ";
            out += &(te("rg_footer_help"));
            out += "\n  </p>\n\n</div>\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n</body></html>\n";
            out
        }
        _ => String::new(),
    }
}

}

pub(crate) mod night7_public {
//! night-batch-7 public পেজ — native Rust rendering (partials.rs থেকে আলাদা ফাইল)।
//! helper গুলো partials.rs থেকে হুবহু নকল করা, যাতে এই ফাইল নিজে নিজেই সম্পূর্ণ থাকে।
use serde_json::{json, Value};
use std::path::Path;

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

/// EJS <%= %> escape (ejs-utils escapeXML)
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
}
/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে

/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে
fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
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
/// JS Number(v); ঘর না থাকলে undefined → NaN

/// intl.js new Date(v).toLocaleDateString('en-US'|'bn-BD') (UTC)
fn locale_day(v: Option<&Value>, en: bool) -> String {
    let s = locale_date(v, en);
    s.split(", ").next().unwrap_or(&s).to_string()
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
/// intl.js new Date(v).toLocaleString('en-GB') (UTC)

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}
/// admin-layout include

fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}

/// night-batch-7 পেজ — আলাদা function, নইলে render()-এর stack frame বড় হয়
#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "help-center" => {
            let cl = { let v = get(&l, "communityLinks"); if truthy(v) { v.clone() } else { json!({}) } };
            let mut out = String::new();
            out += "<!DOCTYPE html>\n<html lang=\"bn\">\n<head>\n    <meta charset=\"UTF-8\">\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n    <title>";
            out += &(te("help_center_title"));
            out += "</title>\n    <link rel=\"stylesheet\" href=\"/fonts/fontawesome/css/all.min.css?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\">\n    <style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n        * {\n            margin: 0;\n            padding: 0;\n            box-sizing: border-box;\n            font-family: 'Segoe UI', 'Nikosh', 'SolaimanLipi', sans-serif;\n        }\n\n        body {\n            background: linear-gradient(135deg, #0A1C14 0%, #006A4E 100%);\n            display: flex;\n            justify-content: center;\n            align-items: center;\n            min-height: 100vh;\n            padding: 20px;\n        }\n\n        .container {\n            width: 100%;\n            max-width: 1200px;\n            background-color: white;\n            border-radius: 15px;\n            box-shadow: 0 10px 30px rgba(0, 0, 0, 0.3);\n            overflow: hidden;\n            display: flex;\n            flex-direction: column;\n        }\n\n        .header {\n            background: linear-gradient(90deg, #0A1C14 0%, #006A4E 50%, #0A1C14 100%);\n            color: white;\n            padding: 20px;\n            text-align: center;\n            position: relative;\n        }\n\n        .header h1 {\n            font-size: 28px;\n            margin-bottom: 5px;\n        }\n\n        .header p {\n            font-size: 16px;\n            opacity: 0.9;\n        }\n\n        .header::after {\n            content: '';\n            position: absolute;\n            bottom: 0;\n            left: 0;\n            width: 100%;\n            height: 3px;\n            background: linear-gradient(90deg, #D4A72C, #D62828);\n        }\n\n        .main-content {\n            display: flex;\n            flex: 1;\n            height: 500px;\n        }\n\n        .sidebar {\n            width: 280px;\n            background-color: var(--text-accent);\n            color: white;\n            padding: 20px;\n            display: flex;\n            flex-direction: column;\n            overflow-y: auto;\n        }\n\n        .logo {\n            text-align: center;\n            margin-bottom: 30px;\n            padding-bottom: 20px;\n            border-bottom: 1px solid rgba(255, 255, 255, 0.2);\n        }\n\n        .logo h2 {\n            font-size: 22px;\n            margin-top: 10px;\n        }\n\n        .category-list {\n            list-style: none;\n            margin-top: 20px;\n        }\n\n        .category-list li {\n            margin-bottom: 10px;\n        }\n\n        .category-list a {\n            display: flex;\n            align-items: center;\n            padding: 12px 15px;\n            color: white;\n            text-decoration: none;\n            background-color: rgba(255, 255, 255, 0.1);\n            border-radius: 8px;\n            transition: background-color 0.3s;\n        }\n\n        .category-list a:hover {\n            background-color: rgba(255, 255, 255, 0.2);\n        }\n\n        .category-list i {\n            margin-right: 10px;\n            font-size: 16px;\n            width: 20px;\n            text-align: center;\n        }\n\n        .category-list a.community-telegram {\n            background-color: #2AABEE;\n        }\n\n        .category-list a.community-facebook {\n            background-color: #1877F2;\n        }\n\n        .category-list a.community-link:hover {\n            filter: brightness(1.1);\n        }\n\n        .live-agent {\n            flex: 1;\n            display: flex;\n            flex-direction: column;\n            align-items: center;\n            justify-content: center;\n            gap: 16px;\n            padding: 30px 20px;\n            text-align: center;\n            color: #333;\n            background-color: #f9f9f9;\n        }\n\n        .live-agent > i {\n            font-size: 42px;\n            color: #008F5A;\n        }\n\n        .live-agent-button {\n            background-color: #008F5A;\n            color: white;\n            border-radius: 20px;\n            padding: 12px 24px;\n            font-weight: bold;\n            text-decoration: none;\n        }\n\n        .live-agent-button:hover {\n            background-color: #0A3D2C;\n        }\n\n        @media (max-width: 768px) {\n            .main-content {\n                flex-direction: column;\n                height: auto;\n            }\n\n            .sidebar {\n                width: 100%;\n                padding: 15px;\n            }\n\n            .category-list {\n                display: flex;\n                overflow-x: auto;\n                gap: 10px;\n            }\n\n            .category-list li {\n                white-space: nowrap;\n                margin-bottom: 0;\n            }\n        }\n    </style>\n\n<!-- ==================== CSRF টোকেন ==================== -->\n<meta name=\"csrf-token\" content=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n<script src=\"/js/csrf-inject.js?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\"></script>\n</head>\n<body>\n    <div class=\"container\">\n        <div class=\"header\">\n            <h1>";
            out += &(te("help_center_title"));
            out += "</h1>\n            <p>";
            out += &(te("help_center_subtitle"));
            out += "</p>\n        </div>\n\n        <div class=\"main-content\">\n            <div class=\"sidebar\">\n                <div class=\"logo\">\n                    <h2>";
            out += &(te("quick_help"));
            out += "</h2>\n                </div>\n                <h3>";
            out += &(te("category"));
            out += "</h3>\n                <ul class=\"category-list\">\n                    <li><a href=\"/chat?category=deposit\"><i class=\"fas fa-wallet\"></i> ";
            out += &(te("deposit_issue"));
            out += "</a></li>\n                    <li><a href=\"/chat?category=withdraw\"><i class=\"fas fa-money-bill-wave\"></i> ";
            out += &(te("withdraw_issue"));
            out += "</a></li>\n                    <li><a href=\"/chat\"><i class=\"fas fa-right-to-bracket\"></i> ";
            out += &(te("login_issue"));
            out += "</a></li>\n                    <li><a href=\"/chat\"><i class=\"fas fa-gift\"></i> ";
            out += &(te("bonus_issue"));
            out += "</a></li>\n                    <li><a href=\"/chat\"><i class=\"fas fa-ticket-alt\"></i> ";
            out += &(te("ticket_issue"));
            out += "</a></li>\n                    <li><a href=\"/chat\"><i class=\"fas fa-futbol\"></i> ";
            out += &(te("football_issue"));
            out += "</a></li>\n                    <!-- অফিসিয়াল টেলিগ্রাম চ্যানেল ও ফেসবুক গ্রুপ — লিংক utils/communityLinks.js থেকে -->\n                    ";
            out += "\n                    ";
            if truthy(get(&cl, "telegram")) {
            out += "\n                    <li><a href=\"";
            out += &(esc(get(&cl, "telegram")));
            out += "\" class=\"community-link community-telegram\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-telegram-plane\"></i> ";
            out += &(te("community_telegram"));
            out += "</a></li>\n                    ";
            }
            out += "\n                    ";
            if truthy(get(&cl, "facebook")) {
            out += "\n                    <li><a href=\"";
            out += &(esc(get(&cl, "facebook")));
            out += "\" class=\"community-link community-facebook\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-facebook-f\"></i> ";
            out += &(te("community_facebook"));
            out += "</a></li>\n                    ";
            }
            out += "\n                </ul>\n            </div>\n\n            <div class=\"live-agent\">\n                <i class=\"fas fa-headset\"></i>\n                <p>";
            out += &(te("contact_live_agent"));
            out += "</p>\n                <a href=\"/chat\" class=\"live-agent-button\">";
            out += &(te("chat_talk_to_live_agent"));
            out += "</a>\n            </div>\n        </div>\n    </div>\n\n</body>\n</html>\n";
            out
        }
        "news" => {
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz49-1 { color: var(--muted); grid-column: 1/-1; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im49-1 { display: flex; align-items: center; justify-content: space-between; margin-bottom: 1.5rem; flex-wrap: wrap; gap: 1rem; }\n  .im49-2 { font-size: 1.8rem; font-weight: 800; }\n  .im49-3 { display: flex; gap: .75rem; flex-wrap: wrap; }\n  .im49-4 { display: flex; align-items: center; justify-content: center; font-size: 3rem; }\n  .im49-5 { margin-top: .5rem; display: flex; gap: .75rem; }\n</style>\n\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n<div class=\"container page\">\n  <div class=\"im49-1\">\n    <h1 class=\"im49-2\">📰 ";
            out += &(te("sports_news"));
            out += "</h1>\n    <div class=\"im49-3\">\n      ";
            for s in ["", "football", "cricket", "basketball", "tennis"] {
            out += "\n        <a href=\"/news?sport=";
            out += &(esc(&json!(s.to_string())));
            out += "\" class=\"btn btn-sm ";
            out += &(esc(&json!(if (or(get(&l, "sport"), "") == s.to_string()) { "btn-primary".to_string() } else { "btn-outline".to_string() })));
            out += "\">\n          ";
            out += &(esc(&json!(if !s.is_empty() { { let k = s.to_string(); let v = t(&k); if v == k { s.to_string() } else { v } } } else { t("all") })));
            out += "\n        </a>\n      ";
            }
            out += "\n    </div>\n  </div>\n  <div class=\"grid grid-3\">\n    ";
            if (get(&l, "news").as_array().map_or(0, |a| a.len()) as f64 == 0.0) {
            out += "\n      <p class=\"dz49-1\">";
            out += &(te("no_news"));
            out += "</p>\n    ";
            }
            out += "\n    ";
            for n in &get(&l, "news").as_array().cloned().unwrap_or_default() { let n = n;
            out += "\n      <a href=\"/news/";
            out += &(esc(get(n, "id")));
            out += "\" class=\"news-card\">\n        ";
            if truthy(get(n, "image")) {
            out += "\n          <img src=\"";
            out += &(esc(get(n, "image")));
            out += "\" class=\"news-img\" alt=\"";
            out += &(esc(get(n, "title")));
            out += "\" loading=\"lazy\">\n        ";
            } else {
            out += "\n          <div class=\"news-img im49-4\">📰</div>\n        ";
            }
            out += "\n        <div class=\"news-body\">\n          <div class=\"news-title\">";
            out += &(esc(get(n, "title")));
            out += "</div>\n          <div class=\"news-meta im49-5\">\n            <span>";
            out += &(te("author_label"));
            out += ": ";
            out += &(esc(get(n, "author")));
            out += "</span>\n            <span>";
            out += &(te("views_label"));
            out += ": ";
            out += &(esc(get(n, "views")));
            out += "</span>\n            <span>";
            out += &(esc(&json!(locale_day(n.get("created_at"), !((get(&l, "lang").as_str() == Some("bn")))))));
            out += "</span>\n          </div>\n        </div>\n      </a>\n    ";
            }
            out += "\n  </div>\n</div>\n";
            out += &(inc(root, &l, lang, stamp, "partials-footer", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({})));
            out += "\n";
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "partials-floating-promo", json!({})));
            out += "\n</body></html>\n";
            out
        }
        "predictions" => {
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "head", json!({})));
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "navbar", json!({})));
            out += "\n\n<style nonce=\"";
            out += &(esc(get(&l, "cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz102-1 { font-size: 40px; margin-bottom: 10px; }\n    body { background:#0a0a14; color:#e8e8f0; font-family:'Hind Siliguri',sans-serif; margin-bottom:70px; }\n    .container { padding:15px; max-width:600px; margin:0 auto; }\n    .header { margin-bottom:20px; display:flex; align-items:center; gap:10px; }\n    .header h1 { font-size:24px; color:#f5c518; }\n    .prediction-card { background:#12121f; border:1px solid #1e1e35; border-radius:12px; padding:15px; margin-bottom:15px; }\n    .match-time { font-size:12px; color:#7070a0; margin-bottom:8px; }\n    .teams { display:flex; align-items:center; justify-content:space-between; margin-bottom:12px; }\n    .team { text-align:center; flex:1; }\n    .team-name { font-weight:700; font-size:15px; margin-top:5px; }\n    .vs { color:#f5c518; font-weight:900; padding:0 10px; }\n    .league { font-size:13px; color:#f5c518; background:rgba(245,197,24,0.1); padding:4px 10px; border-radius:20px; display:inline-block; margin-bottom:10px; }\n    .prediction-details { border-top:1px solid #1a1a30; padding-top:10px; display:grid; grid-template-columns:1fr 1fr; gap:10px; }\n    .detail-item { font-size:13px; }\n    .detail-label { color:#7070a0; margin-bottom:2px; }\n    .detail-value { font-weight:600; color:#00d26a; }\n    .empty-state { text-align:center; padding:50px 20px; color:#7070a0; }\n</style>\n\n<div class=\"container\">\n    <div class=\"header\">\n        <h1>";
            out += &(te("football_prediction_title"));
            out += "</h1>\n    </div>\n\n    ";
            out += &(inc(root, &l, lang, stamp, "flash", json!({})));
            out += "\n\n    ";
            if (((l.get("predictions").is_some()) && truthy(get(&l, "predictions"))) && (get(&l, "predictions").as_array().map_or(0, |a| a.len()) as f64 > 0.0)) {
            out += "\n        ";
            for item in &get(&l, "predictions").as_array().cloned().unwrap_or_default() { let item = item;
            out += "\n            <div class=\"prediction-card\">\n                <div class=\"league\">";
            out += &(esc(get(item, "league")));
            out += "</div>\n                <div class=\"match-time\">📅 ";
            out += &(esc(get(item, "date")));
            out += " | 🕒 ";
            out += &(esc(get(item, "time")));
            out += "</div>\n                <div class=\"teams\">\n                    <div class=\"team\">\n                        <div class=\"team-name\">";
            out += &(esc(get(item, "home_team")));
            out += "</div>\n                    </div>\n                    <div class=\"vs\">VS</div>\n                    <div class=\"team\">\n                        <div class=\"team-name\">";
            out += &(esc(get(item, "away_team")));
            out += "</div>\n                    </div>\n                </div>\n                <div class=\"prediction-details\">\n                    <div class=\"detail-item\">\n                        <div class=\"detail-label\">";
            out += &(te("prediction"));
            out += ":</div>\n                        <div class=\"detail-value\">";
            out += &(esc(get(item, "prediction")));
            out += "</div>\n                    </div>\n                    <div class=\"detail-item\">\n                        <div class=\"detail-label\">";
            out += &(te("probability"));
            out += ":</div>\n                        <div class=\"detail-value\">";
            out += &(esc(get(item, "probability")));
            out += "%</div>\n                    </div>\n                    <div class=\"detail-item\">\n                        <div class=\"detail-label\">";
            out += &(te("odds_home"));
            out += ":</div>\n                        <div class=\"detail-value\">";
            out += &(esc(get(item, "odds_home")));
            out += "</div>\n                    </div>\n                    <div class=\"detail-item\">\n                        <div class=\"detail-label\">";
            out += &(te("odds_away"));
            out += ":</div>\n                        <div class=\"detail-value\">";
            out += &(esc(get(item, "odds_away")));
            out += "</div>\n                    </div>\n                </div>\n            </div>\n        ";
            }
            out += "\n    ";
            } else {
            out += "\n        <div class=\"empty-state\">\n            <div class=\"dz102-1\">🏟️</div>\n            <p>";
            out += &(te("no_predictions_msg"));
            out += "</p>\n        </div>\n    ";
            }
            out += "\n</div>\n\n";
            out += &(inc(root, &l, lang, stamp, "bottom-nav", json!({"activePage": "matches"})));
            out += "\n";
            out += "\n";
            out += &(inc(root, &l, lang, stamp, "partials-floating-promo", json!({})));
            out += "\n</body></html>\n";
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
            if truthy(get(&l, "showHomeFeatures")) {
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
        "partials-floating-promo" => {
            let mut out = String::new();
            if !truthy(get(&l, "isAgentUser")) {
            out += "<!-- ভাসমান প্রোমো + প্যানেল + দৈনিক রিওয়ার্ড (গ্লাস মডাল) -->\n";
            let popup_lang = if get(&l, "lang").as_str() == Some("en") { "en" } else { "bn" };
            let popup_images: Vec<String> = (1..=4).map(|n| format!("/images/popups/offer-{n}-{popup_lang}.webp")).collect();
            let popup_titles: Vec<String> = (1..=4).map(|n| t(&format!("pp_pop_{n}"))).collect();
            let mut popup_words = serde_json::Map::new();
            for k in ["taken", "locked", "claim", "wait", "won", "done", "problem", "pick", "egg_taken", "egg_locked", "egg_more"] {
                popup_words.insert(k.to_string(), json!(t(&format!("drp_{k}"))));
            }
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
            out += &(json_safe(json!({"images": popup_images, "titles": popup_titles, "words": popup_words, "popup": if truthy(get(&l, "promoPopup")) { get(&l, "promoPopup").clone() } else { Value::Null }})));
            out += "</script>\n<script src=\"/js/views/partials-floating-promo.js?v=";
            out += &(esc(&json!(or(get(&l, "assetVersion"), "dev"))));
            out += "\"></script>\n\n";
            }
            out
        }
        _ => String::new(),
    }
}

}

pub(crate) mod night6 {
//! night-batch-6 পেজসমূহ native Rust-এ; registration partials.rs-এ।
use super::super::*;

/// t.xxx (locale table-এর ঘর, <%= %> escape সহ); ঘর না থাকলে খালি
fn tp(table: &Value, key: &str) -> String { esc(table.get(key).unwrap_or(&Value::Null)) }
/// t.xxx-এর কাঁচা মান; ঘর না থাকলে খালি
fn tval(table: &Value, key: &str) -> String { text(table.get(key).unwrap_or(&Value::Null)) }
/// String(t.xxx): ঘর না থাকলে "undefined", null হলে "null"
fn tval_undef(table: &Value, key: &str) -> String { string_of(table.get(key)) }
/// new Date(v).toLocaleString('en-GB'|'bn-BD')
fn gb_bn(v: Option<&Value>, en: bool) -> String { if en { gb_datetime(v) } else { locale_date(v, false) } }
/// new Date(v).toLocaleString('en-GB'|'bn-BD', { timeZone: 'Asia/Dhaka' })
fn dhaka_locale(v: &Value, en_gb: bool) -> String {
    let Some(ms) = date_ms(Some(v)) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms + 6 * 3_600_000);
    if en_gb { format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}") }
    else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        bangla_digits(&format!("{d}/{m}/{y}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" }))
    }
}
/// admin/tickets dt(): en-GB অথবা —
fn dt_gb(v: &Value) -> String { if truthy(v) { gb_datetime(Some(v)) } else { "—".into() } }
/// s[0].toUpperCase()
fn first_upper(v: &Value) -> String {
    text(v).chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default()
}
/// Number(v).toLocaleString('en-US'|'bn-BD', { minimumFractionDigits: 2, maximumFractionDigits: 2 })
fn fmt2(v: &Value, en: bool) -> String {
    let n = js_num(Some(v));
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.2}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, "00"));
    let out = format!("{}{}.{frac}", if n < 0.0 { "-" } else { "" }, group_num(whole, en));
    if en { out } else { bangla_digits(&out) }
}
/// Number#toFixed(0)
fn to_fixed0(n: f64) -> String {
    if n.is_nan() { return "NaN".into(); }
    if n.is_infinite() { return if n < 0.0 { "-Infinity".into() } else { "Infinity".into() }; }
    format!("{}", (n + 0.5).floor() as i64)
}
/// toLocaleDateString('en-GB'|'bn-BD', { timeZone: 'Asia/Dhaka', weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' }); ms ঢাকার সময়ে সরানো
fn long_day(ms: i64, en: bool) -> String {
    let (y, m, d, ..) = ymd_hms(ms);
    let wd = ((ms.div_euclid(86_400_000) % 7) + 11) % 7;
    if en {
        const WD: [&str; 7] = ["Sunday","Monday","Tuesday","Wednesday","Thursday","Friday","Saturday"];
        const MO: [&str; 12] = ["January","February","March","April","May","June","July","August","September","October","November","December"];
        format!("{}, {d} {} {y}", WD[wd as usize], MO[(m - 1) as usize])
    } else {
        const WD: [&str; 7] = ["রবিবার","সোমবার","মঙ্গলবার","বুধবার","বৃহস্পতিবার","শুক্রবার","শনিবার"];
        const MO: [&str; 12] = ["জানুয়ারি","ফেব্রুয়ারি","মার্চ","এপ্রিল","মে","জুন","জুলাই","আগস্ট","সেপ্টেম্বর","অক্টোবর","নভেম্বর","ডিসেম্বর"];
        bangla_digits(&format!("{}, {d} {}, {y}", WD[wd as usize], MO[(m - 1) as usize]))
    }
}

/// night-batch-6 পেজসমূহ — আলাদা function, নইলে render()-এর stack frame overflow হয়
#[inline(never)]
pub(crate) fn render_night6(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str, table: &Value,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let mut out = String::new();
    match name {
        "leaderboard" => {
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n";
            out += &(inc(root,l,lang,stamp,"navbar",json!({})));
            out += "\n\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz88-1 { padding-top: 14px; padding-bottom: 90px; }\n  .dz88-2 { font-size: 1.8rem; font-weight: 800; margin-bottom: 1.5rem; }\n  .dz88-3 { flex: 1; }\n  .dz88-4 { font-weight: 700; color: var(--text-main); }\n  .dz88-5 { font-size: 11px; color: var(--text-muted); }\n  .dz88-6 { font-size: 0.7rem; color: var(--text-muted); }\n  .dz88-7 { padding: 40px; }\n  .dz88-8 { color: var(--text-muted); }\n  .leader-row {\n    background: var(--bg-card);\n    border: 1px solid var(--border-glass);\n    border-radius: 12px;\n    padding: 12px 16px;\n    margin-bottom: 8px;\n    display: flex;\n    align-items: center;\n    gap: 12px;\n  }\n  .rank {\n    font-family: 'Teko', sans-serif;\n    font-size: 1.4rem;\n    font-weight: 700;\n    width: 30px;\n    color: var(--text-muted);\n  }\n  .rank-1 { color: #facc15; font-size: 1.8rem; }\n  .rank-2 { color: var(--text-muted); font-size: 1.6rem; }\n  .rank-3 { color: #92400e; font-size: 1.5rem; }\n\n  .avatar {\n    width: 40px;\n    height: 40px;\n    border-radius: 50%;\n    background: var(--grad-primary);\n    display: flex;\n    align-items: center;\n    justify-content: center;\n    color:var(--text-main);\n    font-weight: 700;\n    font-size: 1.1rem;\n    box-shadow: 0 0 10px rgba(245,158,11,0.2);\n  }\n  .pts {\n    font-family: 'Teko', sans-serif;\n    font-size: 1.3rem;\n    font-weight: 700;\n    color: var(--text-accent);\n    margin-left: auto;\n  }\n</style>\n\n<div class=\"container dz88-1\">\n  <h1 class=\"dz88-2\">🏆 ";
            out += &(tp(table,"menu_leaderboard"));
            out += "</h1>\n\n  ";
            let users = get(l,"users").as_array().cloned().unwrap_or_default(); for (i,u) in users.iter().enumerate() {
            out += "\n    <div class=\"leader-row\">\n      <div class=\"rank rank-";
            out += &(esc(&json!(i+1)));
            out += "\">";
            out += &(esc(&json!(i+1)));
            out += "</div>\n      ";
            if truthy(get(u,"avatar")) {
            out += "\n        <img src=\"";
            out += &(esc(get(u,"avatar")));
            out += "\" class=\"avatar\" alt=\"\">\n      ";
            } else {
            out += "\n        <div class=\"avatar\">";
            out += &(esc(&json!(first_upper(get(u,"username")))));
            out += "</div>\n      ";
            }
            out += "\n      <div class=\"dz88-3\">\n        <div class=\"dz88-4\">";
            out += &(esc(get(u,"username")));
            out += "</div>\n        <div class=\"dz88-5\">\n          ";
            out += &(tp(table,"wins"));
            out += ": ";
            out += &(esc(get(u,"wins")));
            out += " / ";
            out += &(tp(table,"bets_label"));
            out += ": ";
            out += &(esc(get(u,"total_bets")));
            out += "\n        </div>\n      </div>\n      <div class=\"pts\">\n        ";
            out += &(esc(get(u,"total_points")));
            out += " <span class=\"dz88-6\">";
            out += &(te("ui_pts"));
            out += "</span>\n      </div>\n    </div>\n  ";
            }
            out += "\n\n  ";
            if users.is_empty() {
            out += "\n    <div class=\"card text-center dz88-7\">\n      <p class=\"dz88-8\">";
            out += &(esc(&json!(or(table.get("no_data").unwrap_or(&Value::Null),"No data found"))));
            out += "</p>\n    </div>\n  ";
            }
            out += "\n</div>\n\n";
            out += &(inc(root,l,lang,stamp,"bottom-nav",json!({})));
            out += "\n";
            out += "\n";
            out += &(inc(root,l,lang,stamp,"partials-floating-promo",json!({})));
            out += "\n</body>\n</html>\n";
        }
        "tournament-detail" => {
            let tn = get(l,"tournament").clone(); let participants = get(l,"participants").as_array().cloned().unwrap_or_default();
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz100-1 { color: var(--text-accent); }\n  .dz100-2 { color: var(--muted); margin-bottom: 1.5rem; }\n  .dz100-3 { color: var(--text-accent); font-weight: 700; }\n  .dz100-4 { color: var(--muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im101-1 { margin-bottom: 1.5rem; }\n  .im101-2 { display: flex; flex-wrap: wrap; gap: 1rem; margin-bottom: 1.5rem; }\n  .im101-3 { flex: 1; min-width: 100px; }\n  .im101-4 { display: flex; align-items: center; gap: .75rem; }\n  .im101-5 { display: flex; flex-direction: column; gap: .75rem; font-size: .85rem; }\n  .im101-6 { display: flex; justify-content: space-between; }\n</style>\n\n";
            out += &(inc(root,l,lang,stamp,"navbar",json!({})));
            out += "\n<div class=\"container page\">\n  <button type=\"button\" class=\"btn btn-primary\" data-rm2=\"tournament\" data-id=\"";
            out += &(esc(get(&tn,"id")));
            out += "\">";
            out += &(tp(table,"rm_tn_title"));
            out += "</button>\n  ";
            out += &(inc(root,l,lang,stamp,"flash",json!({})));
            out += "\n  <div class=\"layout-main\">\n    <div>\n      <div class=\"card im101-1\">\n        <div class=\"card-header\">\n          ";
            out += &(esc(get(&tn,"name")));
            out += "\n          <span class=\"status-badge status-";
            out += &(esc(get(&tn,"status")));
            out += "\">";
            out += &(esc(get(&tn,"status")));
            out += "</span>\n        </div>\n        <div class=\"card-body\">\n          <div class=\"im101-2\">\n            <div class=\"stat-card im101-3\">\n              <div class=\"stat-number dz100-1\">";
            out += &(esc(get(&tn,"prize_pool")));
            out += "</div>\n              <div class=\"stat-label\">";
            out += &(te("td_prize_pool"));
            out += "</div>\n            </div>\n            <div class=\"stat-card im101-3\">\n              <div class=\"stat-number\">";
            out += &(esc(&json!(or(get(&tn,"entry_fee"),"Free"))));
            out += "</div>\n              <div class=\"stat-label\">";
            out += &(te("td_entry_fee"));
            out += "</div>\n            </div>\n            <div class=\"stat-card im101-3\">\n              <div class=\"stat-number\">";
            out += &(esc(&json!(participants.len())));
            out += "</div>\n              <div class=\"stat-label\">";
            out += &(te("td_participants"));
            out += "</div>\n            </div>\n          </div>\n          <p class=\"dz100-2\">";
            out += &(esc(get(&tn,"description")));
            out += "</p>\n          ";
            if truthy(get(l,"user")) && !truthy(get(l,"joined")) && get(&tn,"status").as_str()!=Some("completed") {
            out += "\n            <button data-join-tournament class=\"btn btn-primary\">";
            out += &(te("td_join"));
            out += "</button>\n          ";
            } else if truthy(get(l,"joined")) {
            out += "\n            <div class=\"alert alert-success\">";
            out += &(te("td_joined"));
            out += "</div>\n          ";
            }
            out += "\n        </div>\n      </div>\n\n      <div class=\"card\">\n        <div class=\"card-header\">";
            out += &(te("td_leaderboard"));
            out += "</div>\n        <table class=\"table\">\n          <thead><tr><th>";
            out += &(te("td_rank"));
            out += "</th><th>";
            out += &(te("td_player"));
            out += "</th><th>";
            out += &(te("td_points"));
            out += "</th></tr></thead>\n          <tbody>\n            ";
            for (i,p) in participants.iter().enumerate() {
            out += "\n              <tr>\n                <td><span class=\"rank-";
            out += &(esc(&json!(i+1)));
            out += "\">#";
            out += &(esc(&json!(i+1)));
            out += "</span></td>\n                <td class=\"im101-4\">\n                  <div class=\"avatar\">";
            out += &(esc(&json!(first_upper(get(p,"username")))));
            out += "</div>\n                  ";
            out += &(esc(get(p,"username")));
            out += "\n                </td>\n                <td class=\"dz100-3\">";
            out += &(esc(get(p,"points")));
            out += "</td>\n              </tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n\n    <div>\n      <div class=\"card\">\n        <div class=\"card-header\">";
            out += &(te("td_info"));
            out += "</div>\n        <div class=\"card-body\">\n          <div class=\"im101-5\">\n            <div class=\"im101-6\">\n              <span class=\"dz100-4\">";
            out += &(te("td_sport"));
            out += "</span>\n              <span>";
            out += &(esc(get(&tn,"sport")));
            out += "</span>\n            </div>\n            <div class=\"im101-6\">\n              <span class=\"dz100-4\">";
            out += &(te("td_start"));
            out += "</span>\n              <span>";
            out += &(esc(&json!(locale_day(tn.get("start_date"), true))));
            out += "</span>\n            </div>\n            <div class=\"im101-6\">\n              <span class=\"dz100-4\">";
            out += &(te("td_end"));
            out += "</span>\n              <span>";
            out += &(esc(&json!(locale_day(tn.get("end_date"), true))));
            out += "</span>\n            </div>\n            <div class=\"im101-6\">\n              <span class=\"dz100-4\">";
            out += &(te("td_max_players"));
            out += "</span>\n              <span>";
            out += &(esc(get(&tn,"max_participants")));
            out += "</span>\n            </div>\n          </div>\n        </div>\n      </div>\n    </div>\n  </div>\n</div>\n<script type=\"application/json\" id=\"tournament-detailConfig\">";
            out += &(json_safe(json!({"tournamentId": get(&tn,"id")})));
            out += "</script>\n<script src=\"/js/views/tournament-detail.js\"></script>\n";
            out += &(inc(root,l,lang,stamp,"reward-modal-assets",json!({})));
            out += "\n</body></html>\n";
        }
        "profile-chat" => {
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n\n<div class=\"sc-wrap\">\n  <h1 class=\"sc-title\">💬 ";
            out += &(tp(table,"chat_support"));
            out += "</h1>\n\n  <!-- ১) চ্যাট শুরুর আগে ক্যাটাগরি মেনু — সব অপশনই লাইভ এজেন্টের কাছে যায় -->\n  <section class=\"sc-card\" id=\"support-menu\" hidden>\n    <div class=\"sc-head\">";
            out += &(te("chat_menu_title"));
            out += "</div>\n    <div class=\"sc-hint\">";
            out += &(te("chat_menu_hint"));
            out += "</div>\n    <div class=\"sc-grid\">\n      ";
            let cats = get(l,"supportCategories").as_object().cloned().unwrap_or_default(); for (key,c) in &cats {
            out += "\n      <button type=\"button\" class=\"sc-option";
            out += &(esc(&json!(if key=="other" {" sc-option-wide"} else {""})));
            out += "\" data-category=\"";
            out += &(esc(&json!(key.clone())));
            out += "\">";
            out += &(esc(get(c,"icon")));
            out += " ";
            out += &(esc(&json!(t(&text(get(c,"labelKey"))))));
            out += "</button>\n      ";
            }
            out += "\n    </div>\n    <button type=\"button\" class=\"sc-link\" id=\"open-chat\" hidden>";
            out += &(te("chat_open_history"));
            out += "</button>\n  </section>\n\n  <!-- ২) ডিপোজিট/উইথড্র সমস্যার তথ্য ফর্ম -->\n  <section class=\"sc-card\" id=\"report-panel\" hidden>\n    <button type=\"button\" class=\"sc-link sc-back\" data-show-menu>";
            out += &(te("chat_menu_back"));
            out += "</button>\n    <div class=\"sc-head\" id=\"report-title\"></div>\n    <div class=\"sc-hint\">";
            out += &(te("chat_report_intro"));
            out += "</div>\n    <div class=\"sc-hint sc-hint-strong\">";
            out += &(te("chat_report_time_instruction"));
            out += "</div>\n    <button type=\"button\" class=\"sc-notice\" id=\"new-reply-notice\" hidden>";
            out += &(te("chat_new_reply"));
            out += "</button>\n    <form id=\"report-form\" novalidate>\n      <label class=\"sc-label\" for=\"report-sender\">";
            out += &(te("chat_report_sender"));
            out += " <span data-optional=\"senderNumber\" hidden>";
            out += &(te("chat_report_optional"));
            out += "</span></label>\n      <input class=\"sc-input\" id=\"report-sender\" name=\"senderNumber\" type=\"tel\" inputmode=\"tel\" maxlength=\"25\" autocomplete=\"off\" placeholder=\"01XXXXXXXXX\">\n\n      <label class=\"sc-label\" for=\"report-receiver\">";
            out += &(te("chat_report_receiver"));
            out += " <span data-optional=\"receiverNumber\" hidden>";
            out += &(te("chat_report_optional"));
            out += "</span></label>\n      <input class=\"sc-input\" id=\"report-receiver\" name=\"receiverNumber\" type=\"tel\" inputmode=\"tel\" maxlength=\"25\" autocomplete=\"off\" placeholder=\"01XXXXXXXXX\">\n\n      <label class=\"sc-label\" for=\"report-trx\">";
            out += &(te("chat_report_trx"));
            out += " <span data-optional=\"transactionId\" hidden>";
            out += &(te("chat_report_optional"));
            out += "</span></label>\n      <input class=\"sc-input\" id=\"report-trx\" name=\"transactionId\" type=\"text\" maxlength=\"40\" autocomplete=\"off\" autocapitalize=\"characters\">\n\n      <label class=\"sc-label\" for=\"report-time\">";
            out += &(te("chat_report_time"));
            out += " <span data-optional=\"occurredAt\" hidden>";
            out += &(te("chat_report_optional"));
            out += "</span></label>\n      <input class=\"sc-input\" id=\"report-time\" name=\"occurredAt\" type=\"datetime-local\">\n\n      <div class=\"sc-hint\">";
            out += &(te("chat_report_text_only"));
            out += "</div>\n\n      <div class=\"sc-error\" id=\"report-error\" role=\"alert\" hidden></div>\n      <button type=\"submit\" class=\"sc-submit\" id=\"report-submit\">";
            out += &(te("chat_report_submit"));
            out += "</button>\n    </form>\n  </section>\n\n  <!-- ৩) লাইভ এজেন্ট চ্যাট — খুললে পুরো স্ক্রিন (WhatsApp-এর মতো): উপরে ব্যাক, নিচে লেখার ঘর -->\n  <section id=\"live-chat-panel\" class=\"sc-full\" hidden aria-label=\"";
            out += &(te("chat_mode_agent"));
            out += "\">\n    <header class=\"sc-top\" id=\"live-agent-panel\">\n      <button type=\"button\" class=\"sc-top-back\" data-show-menu aria-label=\"";
            out += &(te("chat_menu_back"));
            out += "\" title=\"";
            out += &(te("chat_menu_back"));
            out += "\">←</button>\n      <div class=\"sc-top-avatar\" aria-hidden=\"true\">🎧</div>\n      <div class=\"sc-top-info\">\n        <div class=\"sc-top-name\">";
            out += &(te("chat_mode_agent"));
            out += "</div>\n        <div class=\"sc-top-status\" id=\"support-status-banner\"></div>\n      </div>\n    </header>\n\n    <div class=\"sc-chat\" id=\"chat-container\">\n      <div class=\"sc-messages\" id=\"messages\"></div>\n\n      <div class=\"sc-compose\">\n        <div class=\"sc-row\">\n          <input class=\"sc-text\" type=\"text\" id=\"message-input\" placeholder=\"";
            out += &(tp(table,"message_placeholder"));
            out += "\" autocomplete=\"off\" enterkeyhint=\"send\">\n          <button type=\"button\" class=\"sc-send\" id=\"send-button\" aria-label=\"";
            out += &(tp(table,"send"));
            out += "\" title=\"";
            out += &(tp(table,"send"));
            out += "\">➤</button>\n        </div>\n      </div>\n    </div>\n  </section>\n</div>\n\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* ছোট আকারের লাইভ চ্যাট উইজেট */\n  .sc-wrap { padding: 12px 14px 96px; max-width: 520px; margin: 0 auto; }\n  .sc-wrap [hidden] { display: none !important; }\n  .sc-title { color: var(--text-accent); font-size: 17px; font-weight: 800; margin-bottom: 10px; }\n  .sc-card { background: var(--grad-primary); border-radius: 14px; padding: 14px 12px; }\n  .sc-head { color: #fff; font-weight: 800; font-size: 15px; margin-bottom: 4px; }\n  .sc-hint { color: rgba(255,255,255,0.8); font-size: 11.5px; margin-bottom: 10px; line-height: 1.5; }\n  .sc-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }\n  .sc-option { min-height: 44px; background: rgba(255,255,255,0.12); color: #fff; border: 1px solid rgba(255,255,255,0.25); border-radius: 10px; padding: 8px 10px; font-size: 13.5px; font-weight: 600; cursor: pointer; text-align: left; line-height: 1.4; }\n  .sc-option:hover { background: rgba(255,255,255,0.22); }\n  .sc-option:disabled { opacity: .6; cursor: wait; }\n  .sc-option-wide { grid-column: 1 / -1; text-align: center; }\n  .sc-link { display: block; width: 100%; background: none; border: none; color: #fff; font-size: 12px; font-weight: 700; padding: 10px 0 0; cursor: pointer; text-decoration: underline; }\n  .sc-back { width: auto; padding: 0 0 8px; text-decoration: none; }\n  .sc-notice { display: block; width: 100%; margin-bottom: 8px; padding: 8px; border: none; border-radius: 8px; background: #fff; color: #065f46; font-size: 12px; font-weight: 800; cursor: pointer; }\n  .sc-label { display: block; color: #fff; font-size: 12px; font-weight: 700; margin: 0 0 3px; }\n  .sc-input { display: block; width: 100%; box-sizing: border-box; background: #fff; color: #111; border: 2px solid transparent; border-radius: 8px; padding: 6px 10px; font-size: 16px; margin-bottom: 8px; outline: none; min-height: 36px; }\n  .sc-input:focus { border-color: var(--gold); }\n  .sc-input-invalid { border-color: #ef4444; }\n  .sc-hint-strong { font-weight: 700; color: #fde68a; }\n    border: 2px dashed rgba(255,255,255,0.65); border-radius: 14px; background: rgba(255,255,255,0.1); color: #fff; font-size: 12.5px; font-weight: 700; }\n  .sc-wrap div.sc-error { background: #fef2f2 !important; color: #b91c1c !important; -webkit-text-fill-color: #b91c1c; border-radius: 8px; padding: 6px 10px; font-size: 12px; font-weight: 700; margin: 0 0 8px; }\n  .sc-submit { width: 100%; padding: 9px; border: none; border-radius: 8px; background: var(--grad-gold); color: #000; font-weight: 800; font-size: 13px; cursor: pointer; }\n  .sc-submit:disabled { opacity: .6; cursor: wait; }\n  /* ---- লাইভ চ্যাট: পুরো স্ক্রিন, WhatsApp-এর মতো ---- */\n  /* উচ্চতা --sc-vh থেকে (JS visualViewport দিয়ে বসায়) — কিবোর্ড খুললে লেখার ঘর কিবোর্ডের ঠিক ওপরে থাকে, পাতা লাফায় না */\n  .sc-wrap .sc-full { position: fixed; left: 0; right: 0; top: 0; height: var(--sc-vh, 100dvh); z-index: 1200; display: flex; flex-direction: column; background: var(--bg-main, #0b141a); }\n  .sc-top { flex: 0 0 auto; display: flex; align-items: center; gap: 10px; padding: 8px 12px; padding-top: calc(8px + env(safe-area-inset-top)); background: var(--bg-surface, #1f2c34); border-bottom: 1px solid var(--border-glass); }\n  .sc-wrap .sc-top-back { flex: 0 0 auto; width: 40px; height: 40px; min-height: 0; border-radius: 50%; border: none; background-color: transparent !important; color: var(--text-main); font-size: 22px; line-height: 1; cursor: pointer; }\n  .sc-top-avatar { flex: 0 0 40px; width: 40px; height: 40px; border-radius: 50%; display: flex; align-items: center; justify-content: center; font-size: 20px; background: var(--grad-primary); }\n  .sc-top-info { flex: 1; min-width: 0; }\n  .sc-top-name { color: var(--text-main); font-weight: 800; font-size: 16px; line-height: 1.2; }\n  .sc-top-status { color: var(--text-muted); font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }\n  .sc-chat { flex: 1; min-height: 0; display: flex; flex-direction: column; }\n  .sc-messages { flex: 1; min-height: 0; overflow-y: auto; -webkit-overflow-scrolling: touch; overscroll-behavior: contain; padding: 12px 10px; display: flex; flex-direction: column; gap: 4px; }\n  .sc-msg { display: flex; margin-top: 6px; }\n  .sc-msg.sc-in { justify-content: flex-start; }\n  .sc-msg.sc-out { justify-content: flex-end; }\n  .sc-bubble { max-width: 80%; padding: 6px 9px 4px; border-radius: 10px; box-shadow: 0 1px 1px rgba(0,0,0,.25); }\n  .sc-in .sc-bubble { background: rgba(255,255,255,0.12); color: var(--text-main); border-top-left-radius: 2px; }\n  .sc-out .sc-bubble { background: #005c4b; color: #e9edef; border-top-right-radius: 2px; }\n  .sc-bubble-text { margin: 0; font-size: 15px; line-height: 1.4; white-space: pre-wrap; overflow-wrap: anywhere; }\n  .sc-bubble-media { display: block; max-width: 100%; width: 240px; border-radius: 8px; margin-bottom: 4px; cursor: pointer; }\n  .sc-bubble-time { display: block; text-align: right; font-size: 10.5px; opacity: .7; margin-top: 2px; }\n  .sc-compose { flex: 0 0 auto; padding: 6px 8px; padding-bottom: calc(6px + env(safe-area-inset-bottom)); background: var(--bg-surface, #1f2c34); border-top: 1px solid var(--border-glass); }\n  .sc-row { display: flex; gap: 8px; align-items: center; }\n  /* ১৬px — এর কম হলে iPhone লেখার ঘরে চাপলেই পাতা জুম করে বড় হয়ে যায় */\n  .sc-text { flex: 1; min-width: 0; height: 42px; background: rgba(255,255,255,0.08); border: 1px solid var(--border-glass); border-radius: 21px; padding: 0 14px; color: var(--text-main); font-size: 16px; outline: none; }\n  .sc-wrap .sc-send { flex: 0 0 auto; width: 42px; height: 42px; min-height: 0; padding: 0; border-radius: 50%; border: none; background: var(--grad-gold) !important; color: #000; font-size: 18px; font-weight: 800; cursor: pointer; }\n  html.sc-chat-open, html.sc-chat-open body { overflow: hidden; }\n  /* style.css-এর গ্লোবাল `button { background-color: লাল !important }` সেকেন্ডারি বাটনে প্রযোজ্য নয় */\n  .sc-wrap .sc-link { min-height: 0; background-color: transparent !important; border: none; }\n  .sc-wrap .sc-notice { background-color: #fff !important; }\n  /* থিমের গ্লোবাল `color/-webkit-text-fill-color: #fff !important` সাদা বক্সের লেখা অদৃশ্য করে দেয় */\n  body .sc-wrap #report-form input.sc-input { background-color: #fff !important; color: #111 !important; -webkit-text-fill-color: #111 !important; caret-color: #111; color-scheme: light; }\n  body .sc-wrap #report-form input.sc-input::placeholder { color: #9ca3af !important; -webkit-text-fill-color: #9ca3af !important; }\n  body .sc-wrap #report-form #report-error { color: #b91c1c !important; -webkit-text-fill-color: #b91c1c !important; }\n  body .sc-wrap #report-panel #new-reply-notice { color: #065f46 !important; -webkit-text-fill-color: #065f46 !important; }\n  /* লাইট মোডেও পেজের পটভূমি সবুজ থাকে — শিরোনাম ও স্ট্যাটাস সাদা রাখা হয় */\n  body.light-mode .sc-wrap .sc-title { color: #fff !important; -webkit-text-fill-color: #fff !important; }\n  .sc-wrap .sc-preview-clear { min-height: 0; background-color: transparent !important; }\n</style>\n\n<script src=\"/socket.io/socket.io.js\"></script>\n  <script src=\"/js/socket-client.js\"></script>\n<script src=\"/js/content-filter.js\"></script>\n";
            out += "\n<script type=\"application/json\" id=\"chatConfig\">";
            out += &(json_safe({
                let mut cats_json = serde_json::Map::new();
                for (key,c) in &cats {
                    cats_json.insert(key.clone(), json!({"title": format!("{} {}", string_of(c.get("icon")), t(&text(get(c,"labelKey")))),
                        "form": truthy(get(c,"form")), "required": if truthy(get(c,"required")) { get(c,"required").clone() } else { json!([]) }}));
                }
                let mut t_json = serde_json::Map::new();
                for k in ["chat_status_waiting","chat_status_connected","chat_status_resolved"] {
                    if let Some(v) = table.get(k) { t_json.insert(k.into(), v.clone()); }
                }
                for k in ["chat_report_invalid","chat_report_required","chat_report_failed","chat_report_duplicate"] {
                    t_json.insert(k.into(), json!(t(k)));
                }
                json!({"userId": get(get(l,"user"),"id"), "categories": Value::Object(cats_json), "t": Value::Object(t_json)})
            }));
            out += "</script>\n<script src=\"/js/profile-chat.js\"></script>\n\n";
            out += &(inc(root,l,lang,stamp,"navbar",json!({})));
            out += "\n";
            out += &(inc(root,l,lang,stamp,"bottom-nav",json!({})));
            out += "\n";
        }
        "profile-login-history" => {
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz77-1 { padding: 15px; padding-bottom: 100px; }\n  .dz77-2 { color: var(--text-main); text-decoration: none; width: 40px; height: 40px; background: rgba(255,255,255,0.05); border-radius: 50%; display: flex; align-items: center; justify-content: center; }\n  .dz77-3 { color: var(--text-main); font-size: 20px; font-weight: 800; }\n  .dz77-4 { background: var(--bg-card); border: 1px solid var(--border-glass); border-radius: 14px; padding: 14px 16px; }\n  .dz77-5 { color: var(--text-main); font-size: 13px; font-weight: 700; }\n  .dz77-6 { color: var(--text-muted); font-size: 11px; margin-top: 6px; }\n  .dz77-7 { background: rgba(245,158,11,0.15); color: var(--text-accent); font-size: 10px; font-weight: 800; padding: 3px 8px; border-radius: 20px; white-space: nowrap; }\n  .dz77-8 { color: var(--text-muted); font-size: 11px; margin-top: 8px; text-align: right; }\n  .dz77-9 { text-align: center; padding: 40px 0; color: var(--text-muted); font-size: 13px; }\n  .dz77-10 { flex: 1; text-align: center; background: var(--bg-card); border: 1px solid var(--border-glass); color: var(--text-main); padding: 12px; border-radius: 12px; font-size: 12px; font-weight: 700; text-decoration: none; }\n  .dz77-11 { flex: 1; text-align: center; background: var(--grad-gold); color: #000; padding: 12px; border-radius: 12px; font-size: 12px; font-weight: 800; text-decoration: none; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im78-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 20px; }\n  .im78-2 { display: flex; flex-direction: column; gap: 10px; }\n  .im78-3 { display: flex; justify-content: space-between; align-items: flex-start; gap: 10px; }\n  .im78-4 { display: flex; justify-content: space-between; gap: 10px; margin-top: 18px; }\n</style>\n\n\n<div class=\"container dz77-1\">\n  <div class=\"im78-1\">\n    <a class=\"dz77-2\" href=\"/profile/security\" data-back>\n      <i class=\"fas fa-chevron-left\"></i>\n    </a>\n    <h1 class=\"dz77-3\">";
            out += &(tp(table,"login_history_title"));
            out += "</h1>\n  </div>\n\n  ";
            out += &(inc(root,l,lang,stamp,"flash",json!({})));
            out += "\n\n  <div class=\"im78-2\">\n    ";
            let logins = get(l,"logins").as_array().cloned().unwrap_or_default(); if truthy(get(l,"logins")) && !logins.is_empty() {
            out += "\n      ";
            for e in &logins {
            out += "\n        <div class=\"dz77-4\">\n          <div class=\"im78-3\">\n            <div>\n              <div class=\"dz77-5\">\n                <i class=\"fas ";
            out += &(esc(&json!(match get(e,"deviceType").as_str() { Some("Mobile")=>"fa-mobile-screen", Some("Tablet")=>"fa-tablet-screen-button", _=>"fa-desktop" })));
            out += "\"></i>\n                ";
            out += &(esc(get(e,"browser")));
            out += " · ";
            out += &(esc(get(e,"os")));
            out += "\n              </div>\n              <div class=\"dz77-6\">";
            out += &(esc(get(e,"ip")));
            out += &(esc(&json!(if truthy(get(e,"location")) { format!(" · {}", text(get(e,"location"))) } else { String::new() })));
            out += "</div>\n            </div>\n            ";
            if truthy(get(e,"is_new_device")) {
            out += "\n              <span class=\"dz77-7\">";
            out += &(tp(table,"new_device_badge"));
            out += "</span>\n            ";
            }
            out += "\n          </div>\n          <div class=\"dz77-8\">\n            ";
            out += &(esc(&json!(locale_date(e.get("created_at"), lang!="bn"))));
            out += "\n          </div>\n        </div>\n      ";
            }
            out += "\n    ";
            } else if truthy(get(l,"loadError")) {
            out += "\n      <div role=\"alert\" class=\"data-load-error-cell\">";
            out += &(tp(table,"common_history_load_failed"));
            out += "</div>\n    ";
            } else {
            out += "\n      <div class=\"dz77-9\">";
            out += &(tp(table,"no_login_history"));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n\n  ";
            if (truthy(get(l,"page")) && js_num(l.get("page")) > 1.0) || truthy(get(l,"hasMore")) {
            out += "\n    <div class=\"im78-4\">\n      ";
            if js_num(l.get("page")) > 1.0 {
            out += "\n        <a class=\"dz77-10\" href=\"/profile/login-history?page=";
            out += &(esc(&json!(num_str(js_num(l.get("page")) - 1.0))));
            out += "\">";
            out += &(tp(table,"back_to_page_prev"));
            out += "</a>\n      ";
            }
            out += "\n      ";
            if truthy(get(l,"hasMore")) {
            out += "\n        <a class=\"dz77-11\" href=\"/profile/login-history?page=";
            out += &(esc(&json!(num_str(js_num(l.get("page")) + 1.0))));
            out += "\">";
            out += &(tp(table,"back_to_page_next"));
            out += "</a>\n      ";
            }
            out += "\n    </div>\n  ";
            }
            out += "\n</div>\n\n";
            out += &(inc(root,l,lang,stamp,"navbar",json!({})));
            out += "\n";
            out += &(inc(root,l,lang,stamp,"bottom-nav",json!({})));
            out += "\n";
        }
        "profile-loyalty" => {
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz80-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz80-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz80-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz80-4 { background: var(--grad-primary); border-radius: 16px; padding: 24px; margin-bottom: 16px; text-align: center; }\n  .dz80-5 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz80-6 { color: var(--text-white); font-size: 34px; font-weight: 900; }\n  .dz80-7 { color: rgba(255,255,255,0.9); font-size: 13px; margin-top: 4px; }\n  .dz80-8 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; margin-bottom: 16px; }\n  .dz80-9 { color: var(--text-main); font-weight: bold; }\n  .dz80-10 { color: #f59e0b; font-size: 12px; }\n  .dz80-11 { background: rgba(255,255,255,0.1); border-radius: 20px; height: 10px; overflow: hidden; margin-bottom: 6px; }\n  .dz80-12 { color: var(--text-muted); font-size: 11px; }\n  .dz80-13 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 20px; margin-bottom: 16px; }\n  .dz80-14 { color: var(--text-main); font-weight: bold; margin-bottom: 12px; }\n  .dz80-15 { display: flex; justify-content: space-between; align-items: center; background: rgba(255,255,255,0.04); border-radius: 10px; padding: 12px 14px; margin-bottom: 8px; }\n  .dz80-16 { color: var(--text-main); font-size: 13px; font-weight: 600; }\n  .dz80-17 { background: #10b981; color: #fff; border: none; border-radius: 8px; padding: 8px 14px; font-size: 12px; font-weight: bold; cursor: pointer; }\n  .dz80-18 { color: var(--text-main); font-weight: bold; margin-bottom: 6px; }\n  .dz80-19 { color: var(--text-muted); font-size: 12px; margin-bottom: 12px; }\n  .dz80-20 { width: 100%; background: #1e1e1e; border: 1px solid #333; color: #fff; padding: 12px; border-radius: 8px; margin-bottom: 10px; }\n  .dz80-21 { background: rgba(148,163,184,0.1); border-radius: 8px; padding: 12px; color: var(--text-muted); font-size: 13px; text-align: center; }\n  .dz80-22 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 18px; }\n  .dz80-23 { display: flex; justify-content: space-between; align-items: center; padding: 10px 0; border-bottom: 1px solid rgba(255,255,255,0.05); }\n  .dz80-24 { color: var(--text-main); font-size: 13px; }\n  .dz80-25 { color: var(--text-muted); font-size: 13px; text-align: center; padding: 10px; }\n  .dz80-26 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  .dz80-27 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im81-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im81-2 { font-size: 40px; margin-bottom: 4px; }\n  .im81-3 { display: flex; justify-content: space-between; align-items: center; margin-bottom: 8px; }\n  .im81-4 { margin: 0; }\n  .im81-5 { width: 100%; justify-content: center; }\n</style>\n\n";
            out += &(inc(root,l,lang,stamp,"navbar",json!({})));
            out += "\n<div class=\"container dz80-1\">\n  ";
            out += &(inc(root,l,lang,stamp,"flash",json!({})));
            out += "\n\n  ";
            if truthy(get(l,"loadError")) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(tp(table,"common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"im81-1\">\n    <a class=\"dz80-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz80-3\">⭐ ";
            out += &(te("loy_title"));
            out += "</h1>\n  </div>\n\n  ";
            let loy = get(l,"loyalty").clone(); let en = get(l,"lang").as_str()==Some("en"); if truthy(&loy) {
            out += "\n    <!-- পয়েন্ট কার্ড -->\n    <div class=\"dz80-4\">\n      <div class=\"im81-2\">⭐</div>\n      <div class=\"dz80-5\">";
            out += &(te("loy_your_points"));
            out += "</div>\n      <div class=\"dz80-6\">";
            out += &(esc(&json!(locale_num(loy.get("points"), en))));
            out += "</div>\n      <div class=\"dz80-7\">\n        ";
            out += &(esc(&json!(js_replace(&t("loy_coin_value"),"{value}",&locale_num(loy.get("coinValue"), en)))));
            out += "\n      </div>\n    </div>\n\n    <!-- VIP লেভেল প্রোগ্রেস -->\n    ";
            let vip = get(l,"vip").clone(); if truthy(&vip) {
            out += "\n    <div class=\"dz80-8\">\n      <div class=\"im81-3\">\n        <div class=\"dz80-9\">👑 VIP ";
            out += &(esc(&json!(if truthy(get(&vip,"current")) { text(get(get(&vip,"current"),"name")) } else { t("digit_zero") })));
            out += " (";
            out += &(te("loy_level"));
            out += " ";
            out += &(esc(get(&vip,"level")));
            out += ")</div>\n        <a class=\"dz80-10\" href=\"/profile/vip\">";
            out += &(te("loy_details"));
            out += " →</a>\n      </div>\n      <div class=\"dz80-11\">\n        <div style=\"width:";
            out += &(esc(get(&vip,"progress")));
            out += "%;height:100%;background:linear-gradient(90deg,#f59e0b,#fbbf24);\"></div>\n      </div>\n      <div class=\"dz80-12\">\n        ";
            if truthy(get(&vip,"next")) {
            out += "\n          ";
            out += &(esc(&json!(js_replace(&t("loy_to_next"),"{value}",&locale_num(vip.get("toNext"), en)))));
            out += "\n        ";
            } else {
            out += "\n          ";
            out += &(te("loy_max_level"));
            out += "\n        ";
            }
            out += "\n      </div>\n    </div>\n    ";
            }
            out += "\n\n    <!-- রিডেমশন শপ -->\n    <div class=\"dz80-13\">\n      <div class=\"dz80-14\">🛍️ ";
            out += &(te("loy_redemption_shop"));
            out += "</div>\n      ";
            for item in [(100i64,t("loy_item_10")), (500,t("loy_item_50")), (1000,t("loy_item_100"))] {
            out += "\n        <div class=\"dz80-15\">\n          <div>\n            <div class=\"dz80-16\">";
            out += &(esc(&json!(item.1.clone())));
            out += "</div>\n            <div class=\"dz80-12\">";
            out += &(esc(&json!(js_replace(&t("loy_points_needed"),"{value}",&item.0.to_string()))));
            out += "</div>\n          </div>\n          ";
            if js_num(loy.get("points")) >= item.0 as f64 {
            out += "\n            <form class=\"im81-4\" action=\"/profile/loyalty/redeem\" method=\"POST\">\n              <input type=\"hidden\" name=\"points\" value=\"";
            out += &(esc(&json!(item.0)));
            out += "\">\n              <button class=\"dz80-17\" type=\"submit\">";
            out += &(te("loy_redeem"));
            out += "</button>\n            </form>\n          ";
            } else {
            out += "\n            <span class=\"dz80-12\">";
            out += &(te("loy_not_enough_points"));
            out += "</span>\n          ";
            }
            out += "\n        </div>\n      ";
            }
            out += "\n    </div>\n\n    <!-- কাস্টম রূপান্তর -->\n    <div class=\"dz80-13\">\n      <div class=\"dz80-18\">🔄 ";
            out += &(te("loy_custom_convert"));
            out += "</div>\n      <div class=\"dz80-19\">\n        ";
            out += &(esc(&json!(js_replace(&t("loy_convert_rate"),"{min}",&string_of(loy.get("minRedeem"))))));
            out += "\n      </div>\n      ";
            if js_num(loy.get("points")) >= js_num(loy.get("minRedeem")) {
            out += "\n        <form action=\"/profile/loyalty/redeem\" method=\"POST\">\n          <input class=\"dz80-20\" type=\"number\" name=\"points\" placeholder=\"";
            out += &(te("loy_convert_placeholder"));
            out += "\" min=\"";
            out += &(esc(get(&loy,"minRedeem")));
            out += "\" max=\"";
            out += &(esc(get(&loy,"points")));
            out += "\" required>\n          <button type=\"submit\" class=\"btn btn-primary im81-5\">🔄 ";
            out += &(te("loy_convert_button"));
            out += "</button>\n        </form>\n      ";
            } else {
            out += "\n        <div class=\"dz80-21\">\n          ";
            out += &(esc(&json!(js_replace(&t("loy_min_required"),"{min}",&string_of(loy.get("minRedeem"))))));
            out += "\n        </div>\n      ";
            }
            out += "\n    </div>\n\n    <!-- হিস্ট্রি -->\n    <div class=\"dz80-22\">\n      <div class=\"dz80-14\">📜 ";
            out += &(te("loy_history"));
            out += "</div>\n      ";
            let hist = get(&loy,"history").as_array().cloned().unwrap_or_default(); if truthy(get(&loy,"history")) && !hist.is_empty() {
            out += "\n        ";
            for h in &hist {
            out += "\n          <div class=\"dz80-23\">\n            <div>\n              <div class=\"dz80-24\">";
            out += &(esc(&json!(if get(h,"reason").as_str()==Some("earn") { format!("🎮 {}",t("loy_earned")) } else { format!("🔄 {}",t("loy_converted")) })));
            out += "</div>\n              <div class=\"dz80-12\">";
            out += &(esc(&json!(locale_day(h.get("created_at"), en))));
            out += "</div>\n            </div>\n            <div style=\"font-size:14px;font-weight:bold;color:";
            out += &(esc(&json!(if js_num(h.get("points")) >= 0.0 {"#10b981"} else {"#ef4444"})));
            out += ";\">\n              ";
            out += &(esc(&json!(if js_num(h.get("points")) >= 0.0 {"+"} else {""})));
            out += &(esc(get(h,"points")));
            out += "\n            </div>\n          </div>\n        ";
            }
            out += "\n      ";
            } else {
            out += "\n        <div class=\"dz80-25\">";
            out += &(te("loy_no_history"));
            out += "</div>\n      ";
            }
            out += "\n    </div>\n\n    <p class=\"dz80-26\">\n      ";
            out += &(te("loy_info_rate"));
            out += "<br>\n      ";
            out += &(te("loy_info_games"));
            out += "\n    </p>\n\n  ";
            } else {
            out += "\n    <div class=\"dz80-27\">\n      ";
            out += &(te("loy_load_error"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n</div>\n";
            out += &(inc(root,l,lang,stamp,"bottom-nav",json!({})));
            out += "\n</body></html>\n";
        }
        "profile-missions" => {
            out += &(inc(root,l,lang,stamp,"head",json!({})));
            out += "\n<link rel=\"stylesheet\" href=\"/css/reward-pages.css\">\n<style nonce=\"";
            out += &(esc(get(l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz68-1 { padding: 16px; padding-bottom: 100px; max-width: 600px; margin: 0 auto; }\n  .dz68-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz68-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz68-4 { background: var(--grad-primary); border-radius: 16px; padding: 20px; margin-bottom: 16px; text-align: center; }\n  .dz68-5 { color: var(--text-white); font-size: 16px; font-weight: bold; margin-bottom: 4px; }\n  .dz68-6 { color: rgba(255,255,255,0.9); font-size: 13px; }\n  .dz68-7 { flex: 1; padding: 10px; border-radius: 10px; border: none; background: #10b981; color: #fff; font-weight: bold; font-size: 13px; cursor: pointer; }\n  .dz68-8 { flex: 1; padding: 10px; border-radius: 10px; border: none; background: rgba(255,255,255,0.08); color: var(--text-main); font-weight: bold; font-size: 13px; cursor: pointer; }\n  .dz68-9 { color: var(--text-main); font-size: 14px; font-weight: 600; }\n  .dz68-10 { color: #f59e0b; font-size: 13px; font-weight: bold; }\n  .dz68-11 { background: rgba(255,255,255,0.1); border-radius: 20px; height: 10px; overflow: hidden; margin-bottom: 6px; }\n  .dz68-12 { color: var(--text-muted); font-size: 11px; }\n  .dz68-13 { color: #10b981; font-size: 12px; font-weight: bold; }\n  .dz68-14 { margin: 0; }\n  .dz68-15 { background: #10b981; color: #fff; border: none; border-radius: 8px; padding: 6px 16px; font-size: 12px; font-weight: bold; cursor: pointer; }\n  .dz68-16 { color: var(--text-muted); font-size: 12px; }\n  .dz68-17 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 30px; text-align: center; color: var(--text-muted); }\n  .dz68-18 { font-size: .75rem; color: var(--text-muted); text-align: center; margin-top: 1rem; line-height: 1.6; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im69-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im69-2 { font-size: 40px; margin-bottom: 8px; }\n  .im69-3 { display: flex; gap: 8px; margin-bottom: 16px; }\n  .im69-4 { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; }\n  .im69-5 { display: flex; justify-content: space-between; align-items: center; }\n</style>\n\n";
            out += &(inc(root,l,lang,stamp,"navbar",json!({})));
            out += "\n<div class=\"container dz68-1\">\n  ";
            out += &(inc(root,l,lang,stamp,"flash",json!({})));
            out += "\n\n  ";
            if truthy(get(l,"loadError")) {
            out += "\n    <div role=\"alert\" class=\"data-load-error\">\n      ";
            out += &(tp(table,"common_stats_load_failed"));
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"rw-hero\">\n    <a class=\"dz68-2\" href=\"/profile\" data-back aria-label=\"back\">←</a>\n    <span class=\"rw-av\">";
            out += &(esc(&json!(first_upper(&json!(or(get(get(l,"user"),"username"),"?"))))));
            out += "</span>\n    <div><div class=\"rw-nm\">";
            out += &(esc(&json!(if truthy(get(l,"user")) { get(get(l,"user"),"username").clone() } else { json!(false) })));
            out += "</div><div class=\"rw-bal\">৳ ";
            out += &(esc(&json!(fmt2(&json!(if truthy(get(get(l,"user"),"coins")) { js_num(Some(get(get(l,"user"),"coins"))) } else { 0.0 }), get(l,"lang").as_str()==Some("en")))));
            out += "</div></div>\n  </div>\n\n  ";

            let en = get(l,"lang").as_str()==Some("en");
            let mut ms_all: Vec<(Value,&str)> = Vec::new();
            for (period_key, period_label) in [("daily","msn_daily"),("weekly","msn_weekly"),("special","msn_special")] {
                if let Some(a) = get(get(l,"missions"),period_key).as_array() {
                    for m in a { ms_all.push((m.clone(), period_label)); }
                }
            }
            let ms_tabs: Vec<(&str,String,&str,Vec<(Value,&str)>)> = vec![
                ("active", t("msn_tab_active"), "🚀", ms_all.iter().filter(|x| !truthy(get(&x.0,"claimed"))).cloned().collect()),
                ("soon", t("msn_tab_soon"), "⏱", Vec::new()),
                ("done", t("msn_tab_done"), "✔", ms_all.iter().filter(|x| truthy(get(&x.0,"claimed"))).cloned().collect()),
            ];
            let ms_fmt = |n: Option<&Value>| fmt2(&json!(if truthy(n.unwrap_or(&Value::Null)) { js_num(n) } else { 0.0 }), en);

            out += "\n  <div class=\"rw-tabs\" role=\"tablist\">\n    ";
            for tb in &ms_tabs {
            out += "\n      <button class=\"mtab\" role=\"tab\" data-tab=\"";
            out += &(esc(&json!(tb.0)));
            out += "\"><span aria-hidden=\"true\">";
            out += &(esc(&json!(tb.2)));
            out += "</span> ";
            out += &(esc(&json!(tb.1.clone())));
            out += "</button>\n    ";
            }
            out += "\n  </div>\n\n  ";
            for (ti,tb) in ms_tabs.iter().enumerate() {
            out += "\n  <div class=\"mtab-panel ms-list\" data-panel=\"";
            out += &(esc(&json!(tb.0)));
            out += "\" style=\"";
            out += &(esc(&json!(if ti==0 {""} else {"display:none;"})));
            out += "\">\n    ";
            if !tb.3.is_empty() {
            out += "\n      ";
            for x in &tb.3 { let m = &x.0;
            out += "\n        <div class=\"ms-item\">\n          <span class=\"ms-dot\" aria-hidden=\"true\">🏃</span>\n          <div class=\"ms-card\">\n            <div class=\"ms-row\">\n              <span class=\"ms-title\">";
            out += &(esc(&json!(if en && text(get(m,"title")).chars().any(|c| ('\u{0980}'..='\u{09fe}').contains(&c)) {
                js_replace(&js_replace(&t(&format!("ms_auto_{}",text(get(m,"targetType")))),"{p}",&t(&format!("ms_auto_{}",text(get(m,"period"))))),"{n}",&ms_fmt(m.get("target")).trim_end_matches(".00").to_string())
            } else { text(get(m,"title")) })));
            out += "</span>\n              <span class=\"ms-prog\">৳ ";
            out += &(esc(&json!(ms_fmt(m.get("progress")))));
            out += " / ";
            out += &(esc(&json!(ms_fmt(m.get("target")))));
            out += "</span>\n            </div>\n            <div class=\"ms-row ms-row2\">\n              <span class=\"ms-chip\">🎁 ";
            out += &(te("msn_bonus"));
            out += " : ৳ ";
            out += &(esc(&json!(ms_fmt(m.get("reward")))));
            out += "</span>\n              <span class=\"ms-period\">";
            out += &(esc(&json!(t(x.1))));
            out += "</span>\n            </div>\n            <div class=\"rw-bar\"><i style=\"width:";
            out += &(esc(get(m,"pct")));
            out += "%\"></i></div>\n            <div class=\"ms-row\">\n              ";
            if truthy(get(m,"claimed")) {
            out += "\n                <span class=\"dz68-13\">✅ ";
            out += &(te("cb_claimed"));
            out += "</span>\n              ";
            } else if truthy(get(m,"done")) {
            out += "\n                <form class=\"dz68-14\" action=\"/profile/missions/claim/";
            out += &(esc(get(m,"id")));
            out += "\" method=\"POST\">\n                  <button class=\"rw-claimbtn\" type=\"submit\">";
            out += &(te("msn_claim"));
            out += "</button>\n                </form>\n              ";
            } else {
            out += "\n                <span class=\"dz68-16\">";
            out += &(te("msn_in_progress"));
            out += "</span>\n              ";
            }
            out += "\n              <span class=\"ms-pct\">";
            out += &(esc(&json!(to_fixed0(js_num(m.get("pct"))))));
            out += "%</span>\n            </div>\n          </div>\n        </div>\n      ";
            }
            out += "\n    ";
            } else {
            out += "\n      <div class=\"dz68-17\">";
            out += &(te("msn_none"));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n  ";
            }
            out += "\n\n  <script src=\"/js/views/profile-missions.js\"></script>\n\n  <p class=\"dz68-18\">\n    ⏰ ";
            out += &(te("msn_info_1"));
            out += "<br>\n    ";
            out += &(te("msn_info_2"));
            out += "\n  </p>\n\n</div>\n";
            out += &(inc(root,l,lang,stamp,"bottom-nav",json!({})));
            out += "\n</body></html>\n";
        }
        _ => {}
    }
    out
}

}