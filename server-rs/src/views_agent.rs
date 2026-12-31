// agent পেজসমূহ native Rust-এ; registration partials.rs-এ।

pub(crate) mod night1 {
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                       t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "agent-partials-shell" => {
            let _v = or(get(&l, "assetVersion"), "dev");
            let _base = format!("/ag/{}/panel", text(get(&l, "code")));
            let _view = or(get(&l, "view"), "");
            let _nav: Vec<Value> = vec![
                json!({"v": "users", "href": _base.clone(), "icon": "fa-users", "label": t("agent_nav_users")}),
                json!({"v": "create", "href": format!("{}?view=create", _base), "icon": "fa-user-plus", "label": t("agent_user_create_heading")}),
                json!({"v": "link", "href": format!("{}?view=link", _base), "icon": "fa-link", "label": t("agent_user_link")}),
                json!({"v": "history", "href": format!("{}?view=history", _base), "icon": "fa-clock-rotate-left", "label": t("agent_nav_history")}),
                json!({"v": "ledger", "href": format!("{}?view=ledger", _base), "icon": "fa-receipt", "label": t("agent_nav_statement")}),
                json!({"v": "summary", "href": format!("{}?view=summary", _base), "icon": "fa-chart-simple", "label": t("agent_nav_summary")}),
            ];
            let mut out = String::new();
            if get(&l, "part").as_str() == Some("open") {
            out += "<!DOCTYPE html>\n<html lang=\"";
            out += &(esc(&json!((if get(&l, "lang").as_str() == Some("en") { "en".to_string() } else { "bn".to_string() }))));
            out += "\" data-theme=\"dark\">\n<head>\n    <meta charset=\"UTF-8\">\n    <meta name=\"viewport\" content=\"width=1280, viewport-fit=cover\">\n    <meta name=\"robots\" content=\"noindex, nofollow\">\n    <title>";
            out += &(esc(get(&l, "title")));
            out += "</title>\n    <script src=\"/js/admin-theme-init.js?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\"></script>\n    <link rel=\"preload\" href=\"/fonts/admin/inter-latin-400-normal.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n    <link rel=\"preload\" href=\"/fonts/admin/hind-siliguri-bengali-400-normal.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n    <link rel=\"stylesheet\" href=\"/css/admin-tokens.css?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\">\n    <link rel=\"stylesheet\" href=\"/fonts/fontawesome/css/all.min.css?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\">\n    <link rel=\"stylesheet\" href=\"/css/admin-ui.css?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\">\n    <link rel=\"stylesheet\" href=\"/css/agent-panel.css?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\">\n    <meta name=\"theme-color\" content=\"rgb(7, 10, 15)\">\n    <meta name=\"csrf-token\" content=\"";
            out += &(esc(&json!((if truthy(get(&l, "csrfToken")) { text(get(&l, "csrfToken")) } else { "".to_string() }))));
            out += "\">\n    <meta name=\"ui-confirm-ok\" content=\"";
            out += &(te("ui_confirm_ok"));
            out += "\">\n    <meta name=\"ui-confirm-cancel\" content=\"";
            out += &(te("ui_confirm_cancel"));
            out += "\">\n    <script src=\"/js/csrf-inject.js?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\"></script>\n    <script src=\"/js/ui-hooks.js\" defer></script>\n    <script src=\"/js/agent-panel.js?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\" defer></script>\n</head>\n<body class=\"adm-root ag-root\">\n  <header class=\"ag-top\">\n    <div class=\"ag-top__in\">\n      ";
            if truthy(get(&l, "backHref")) {
            out += "\n        <a class=\"ag-iconbtn\" href=\"";
            out += &(esc(get(&l, "backHref")));
            out += "\" aria-label=\"";
            out += &(te("agent_back_to_panel"));
            out += "\"><i class=\"fas fa-arrow-left\" aria-hidden=\"true\"></i></a>\n      ";
            }
            out += "\n      <a class=\"ag-brand\" href=\"";
            out += &(esc(&json!(_base.clone())));
            out += "\" aria-label=\"";
            out += &(te("agent_panel_title"));
            out += "\">\n        <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"Bet420\" decoding=\"async\"></picture>\n      </a>\n      <span class=\"ag-who\"><i class=\"fas fa-user-tie\" aria-hidden=\"true\"></i> ";
            out += &(esc(get(get(&l, "agent"), "username")));
            out += "</span>\n      <div class=\"ag-bal\">\n        <div class=\"ag-bal__item\">\n          <span class=\"ag-bal__label\">";
            out += &(te("agent_my_balance"));
            out += "</span>\n          <strong class=\"ag-bal__value\">";
            out += &(esc(&json!(format!("৳{}", money2(get(get(&l, "agent"), "balance"))))));
            out += "</strong>\n        </div>\n        ";
            if l.get("usersTotal").is_some() && !get(&l, "usersTotal").is_null() {
            out += "\n        <div class=\"ag-bal__item ag-bal__item--sub\">\n          <span class=\"ag-bal__label\">";
            out += &(te("agent_users_balance"));
            out += "</span>\n          <strong class=\"ag-bal__value\">";
            out += &(esc(&json!(format!("৳{}", money2(get(&l, "usersTotal"))))));
            out += "</strong>\n        </div>\n        ";
            }
            out += "\n      </div>\n      <form method=\"POST\" action=\"/ag/";
            out += &(esc(get(&l, "code")));
            out += "/logout\" class=\"ag-logout\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--sm\"><i class=\"fas fa-right-from-bracket\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_logout_btn"));
            out += "</button>\n      </form>\n    </div>\n    <nav class=\"ag-nav\" aria-label=\"";
            out += &(te("agent_menu_open"));
            out += "\">\n      <div class=\"ag-nav__in\">\n        ";
            for n in _nav { let n = &n;
            let on = _view == text(get(n, "v"));
            out += "\n          <a class=\"ag-nav__link";
            out += &(esc(&json!((if on { " is-active".to_string() } else { "".to_string() }))));
            out += "\" href=\"";
            out += &(esc(get(n, "href")));
            out += "\"";
            if on {
            out += " aria-current=\"page\"";
            }
            out += "><i class=\"fas ";
            out += &(esc(get(n, "icon")));
            out += "\" aria-hidden=\"true\"></i> ";
            out += &(esc(get(n, "label")));
            out += "</a>\n        ";
            }
            out += "\n      </div>\n    </nav>\n  </header>\n\n  <main class=\"ag-main\">\n    ";
            out += &(inc(root, &l, lang, stamp, "agent-flash", json!({})));
            out += "\n";
            } else {
            out += "  </main>\n  <script src=\"/js/admin-ui.js?v=";
            out += &(esc(&json!(_v.clone())));
            out += "\"></script>\n</body>\n</html>\n";
            }
            out
        }
        "agent-user" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let s = get(get(get(&l, "h"), "byTab"), "all").clone();
            let tab_label = |v: &Value| -> String { match v.as_str() { Some("all") => t("bh_tab_all"), Some("slots") => t("bh_tab_slots"), Some("live") => t("bh_tab_live"), Some("poker") => t("bh_tab_poker"), Some("sports") => t("bh_tab_sports"), Some("fishing") => t("bh_tab_fishing"), Some("lottery") => t("bh_tab_lottery"), _ => text(v) } };
            let st_label = |v: &Value| -> String { match v.as_str() { Some("won") => t("agent_bet_won"), Some("lost") => t("agent_bet_lost"), Some("pending") => t("agent_bet_pending"), Some("void") => t("bh_status_void"), _ => text(v) } };
            let mut out = String::new();
            out += &(inc(root, &l, lang, stamp, "agent-partials-shell", json!({"part": "open", "title": format!("{} · {}", text(get(get(&l, "u"), "username")), t("agent_panel_title")), "view": "users", "backHref": format!("/ag/{}/panel", text(get(&l, "code")))})));
            out += "\n\n    <section class=\"ui-card ag-profile\">\n      <div class=\"ag-profile__id\">\n        <span class=\"ag-avatar ag-avatar--lg\" aria-hidden=\"true\">";
            out += &(esc(&json!(text(get(get(&l, "u"), "username")).chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default())));
            out += "</span>\n        <div>\n          <h1 class=\"ag-profile__name\">";
            out += &(esc(get(get(&l, "u"), "username")));
            out += "\n            ";
            if truthy(get(get(&l, "u"), "is_banned")) {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &(te("agent_status_blocked"));
            out += "</span>";
            } else {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &(te("agent_status_active"));
            out += "</span>";
            }
            out += "\n          </h1>\n          <p class=\"ag-user__meta\">\n            <span>";
            out += &(te("agent_col_user_id"));
            out += ": <b>#";
            out += &(esc(get(get(&l, "u"), "id")));
            out += "</b></span>\n            <span>";
            out += &(te("agent_col_created"));
            out += ": ";
            out += &(esc(&json!((if truthy(get(get(&l, "u"), "created_at")) { if en { gb_day(Some(get(get(&l, "u"), "created_at"))) } else { locale_day(Some(get(get(&l, "u"), "created_at")), false) } } else { t("agent_never") }))));
            out += "</span>\n            <span>";
            out += &(te("agent_col_last_login"));
            out += ": ";
            out += &(esc(&json!((if truthy(get(get(&l, "u"), "last_login")) { if en { gb_day(Some(get(get(&l, "u"), "last_login"))) } else { locale_day(Some(get(get(&l, "u"), "last_login")), false) } } else { t("agent_never") }))));
            out += "</span>\n          </p>\n        </div>\n      </div>\n      <div class=\"ag-profile__stats\">\n        <div><span class=\"ag-kpi__label\">";
            out += &(te("agent_col_balance"));
            out += "</span><strong class=\"ag-kpi__value\">";
            out += &(esc(&json!(format!("৳{}", money2(get(get(&l, "u"), "coins"))))));
            out += "</strong></div>\n        <div><span class=\"ag-kpi__label\">";
            out += &(te("bh_bet_amount"));
            out += "</span><strong class=\"ag-kpi__value\">";
            out += &(esc(&json!(money2(get(&s, "stake")))));
            out += "</strong></div>\n        <div><span class=\"ag-kpi__label\">";
            out += &(te("bh_pnl"));
            out += "</span><strong class=\"ag-kpi__value ";
            out += &(esc(&json!((if js_num(Some(get(&s, "pnl"))) >= 0.0 { "u-success".to_string() } else { "u-danger".to_string() }))));
            out += "\">";
            out += &(esc(&json!((if js_num(Some(get(&s, "pnl"))) >= 0.0 { "+".to_string() } else { "−".to_string() }))));
            out += &(esc(&json!(money2(&json!((js_num(Some(get(&s, "pnl")))).abs())))));
            out += "</strong></div>\n      </div>\n    </section>\n\n    <div class=\"ag-grid2\">\n      <section class=\"ui-card ui-card--pad\">\n        <h2 class=\"ag-h2\"><i class=\"fas fa-circle-plus u-success\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_user_credit_heading"));
            out += "</h2>\n        <form method=\"POST\" action=\"/ag/";
            out += &(esc(get(&l, "code")));
            out += "/users/";
            out += &(esc(get(get(&l, "u"), "id")));
            out += "/credit\" class=\"ag-inline\" data-confirm=\"";
            out += &(te("agent_user_credit_confirm"));
            out += "\">\n          <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" required placeholder=\"";
            out += &(te("agent_col_amount"));
            out += "\" aria-label=\"";
            out += &(te("agent_col_amount"));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--success\">";
            out += &(te("agent_credit_btn"));
            out += "</button>\n        </form>\n      </section>\n      <section class=\"ui-card ui-card--pad\">\n        <h2 class=\"ag-h2\"><i class=\"fas fa-circle-minus u-danger\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_user_debit_heading"));
            out += "</h2>\n        <form method=\"POST\" action=\"/ag/";
            out += &(esc(get(&l, "code")));
            out += "/users/";
            out += &(esc(get(get(&l, "u"), "id")));
            out += "/debit\" class=\"ag-inline\" data-confirm=\"";
            out += &(te("agent_user_debit_confirm"));
            out += "\" data-confirm-danger>\n          <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" required placeholder=\"";
            out += &(te("agent_col_amount"));
            out += "\" aria-label=\"";
            out += &(te("agent_col_amount"));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--danger\">";
            out += &(te("agent_debit_btn"));
            out += "</button>\n        </form>\n      </section>\n    </div>\n\n    <div class=\"ag-grid2\">\n      <section class=\"ui-card ui-card--pad\">\n        <h2 class=\"ag-h2\"><i class=\"fas fa-key\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_password_heading"));
            out += "</h2>\n        <form method=\"POST\" action=\"/ag/";
            out += &(esc(get(&l, "code")));
            out += "/users/";
            out += &(esc(get(get(&l, "u"), "id")));
            out += "/password\" class=\"u-stack u-stack--sm\" autocomplete=\"off\">\n          <input class=\"ui-input\" type=\"password\" name=\"password\" required minlength=\"8\" autocomplete=\"new-password\" placeholder=\"";
            out += &(te("agent_col_password"));
            out += "\" aria-label=\"";
            out += &(te("agent_col_password"));
            out += "\">\n          <input class=\"ui-input\" type=\"password\" name=\"confirmPassword\" required minlength=\"8\" autocomplete=\"new-password\" placeholder=\"";
            out += &(te("agent_col_password_confirm"));
            out += "\" aria-label=\"";
            out += &(te("agent_col_password_confirm"));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\">";
            out += &(te("agent_password_btn"));
            out += "</button>\n        </form>\n      </section>\n      <section class=\"ui-card ui-card--pad\">\n        <h2 class=\"ag-h2\"><i class=\"fas fa-ban\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_col_status"));
            out += "</h2>\n        <form method=\"POST\" action=\"/ag/";
            out += &(esc(get(&l, "code")));
            out += "/users/";
            out += &(esc(get(get(&l, "u"), "id")));
            out += "/block\" data-confirm=\"";
            out += &(esc(&json!((if truthy(get(get(&l, "u"), "is_banned")) { t("agent_user_unblock_confirm") } else { t("agent_user_block_confirm") }))));
            out += "\"";
            if !(truthy(get(get(&l, "u"), "is_banned"))) {
            out += " data-confirm-danger";
            }
            out += ">\n          <input type=\"hidden\" name=\"blocked\" value=\"";
            out += &(esc(&json!((if truthy(get(get(&l, "u"), "is_banned")) { "0".to_string() } else { "1".to_string() }))));
            out += "\">\n          ";
            if truthy(get(get(&l, "u"), "is_banned")) {
            out += "\n            <button type=\"submit\" class=\"ui-btn ui-btn--success ui-btn--block\">";
            out += &(te("agent_unblock_btn"));
            out += "</button>\n          ";
            } else {
            out += "\n            <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--block\">";
            out += &(te("agent_block_btn"));
            out += "</button>\n          ";
            }
            out += "\n        </form>\n      </section>\n    </div>\n\n    <h2 class=\"ag-h2 ag-sechead\">";
            out += &(te("agent_user_bets_heading"));
            out += "</h2>\n    <div class=\"ui-card ag-tablecard\">\n      <div class=\"ui-table-scroll\">\n        <table class=\"ui-table ui-table--cards\">\n          <thead><tr><th>";
            out += &(te("agent_col_date"));
            out += "</th><th>";
            out += &(te("agent_col_type"));
            out += "</th><th class=\"u-num\">";
            out += &(te("bh_bet_amount"));
            out += "</th><th class=\"u-num\">";
            out += &(te("bh_win"));
            out += "</th><th>";
            out += &(te("agent_col_status"));
            out += "</th></tr></thead>\n          <tbody>\n            ";
            if get(get(&l, "h"), "items").as_array().map_or(0, |a| a.len()) > 0 {
            for b in get(get(&l, "h"), "items").as_array().cloned().unwrap_or_default() { let b = &b;
            out += "\n              <tr>\n                <td class=\"u-small\" data-label=\"";
            out += &(te("agent_col_date"));
            out += "\">";
            out += &(esc(&json!((if en { gb_datetime(Some(get(b, "at"))) } else { locale_date(Some(get(b, "at")), false) }))));
            out += "</td>\n                <td data-label=\"";
            out += &(te("agent_col_type"));
            out += "\">";
            out += &(esc(&json!(({ let _v = tab_label(get(b, "tab")); if !_v.is_empty() { _v } else { text(get(b, "tab")) } }))));
            if truthy(get(b, "title")) {
            out += " · ";
            out += &(esc(get(b, "title")));
            }
            out += "</td>\n                <td class=\"u-num\" data-label=\"";
            out += &(te("bh_bet_amount"));
            out += "\">";
            out += &(esc(&json!(money2(get(b, "stake")))));
            out += "</td>\n                <td class=\"u-num\" data-label=\"";
            out += &(te("bh_win"));
            out += "\">";
            out += &(esc(&json!(money2(get(b, "win")))));
            out += "</td>\n                <td data-label=\"";
            out += &(te("agent_col_status"));
            out += "\">";
            out += &(esc(&json!(({ let _v = st_label(get(b, "status")); if !_v.is_empty() { _v } else { text(get(b, "status")) } }))));
            out += "</td>\n              </tr>\n            ";
            } } else {
            out += "\n              <tr><td colspan=\"5\"><div class=\"ui-empty\">";
            out += &(te("bh_no_data"));
            out += "</div></td></tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n\n    <h2 class=\"ag-h2 ag-sechead\">";
            out += &(te("agent_user_tx_heading"));
            out += "</h2>\n    <div class=\"ui-card ag-tablecard\">\n      <div class=\"ui-table-scroll\">\n        <table class=\"ui-table ui-table--cards\">\n          <thead><tr><th>";
            out += &(te("agent_col_date"));
            out += "</th><th>";
            out += &(te("agent_col_type"));
            out += "</th><th class=\"u-num\">";
            out += &(te("agent_col_amount"));
            out += "</th></tr></thead>\n          <tbody>\n            ";
            if get(&l, "tx").as_array().map_or(0, |a| a.len()) > 0 {
            for x in get(&l, "tx").as_array().cloned().unwrap_or_default() { let x = &x;
            let in_flow = get(x, "type").as_str() == Some("agent_credit");
            out += "\n              <tr>\n                <td class=\"u-small\" data-label=\"";
            out += &(te("agent_col_date"));
            out += "\">";
            out += &(esc(&json!((if en { gb_datetime(Some(get(x, "created_at"))) } else { locale_date(Some(get(x, "created_at")), false) }))));
            out += "</td>\n                <td data-label=\"";
            out += &(te("agent_col_type"));
            out += "\">";
            out += &(esc(&json!((if in_flow { t("agent_kind_user_credit") } else { t("agent_kind_user_debit") }))));
            out += "</td>\n                <td class=\"u-num ";
            out += &(esc(&json!((if in_flow { "u-success".to_string() } else { "u-danger".to_string() }))));
            out += "\" data-label=\"";
            out += &(te("agent_col_amount"));
            out += "\">";
            out += &(esc(&json!((if in_flow { "+".to_string() } else { "−".to_string() }))));
            out += &(esc(&json!(money2(&json!((js_num(Some(get(x, "amount")))).abs())))));
            out += "</td>\n              </tr>\n            ";
            } } else {
            out += "\n              <tr><td colspan=\"3\"><div class=\"ui-empty\">";
            out += &(te("agent_ledger_empty"));
            out += "</div></td></tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n\n";
            out += &(inc(root, &l, lang, stamp, "agent-partials-shell", json!({"part": "close"})));
            out += "\n";
            out
        }
        _ => String::new(),
    }
}

// partials.rs-এর helper-এর নকল (ওই ফাইল না ছুঁয়ে); inc/admin_layout super::render ডাকে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render_value(root, name, &merged(l, extra), lang, stamp)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night_batch1_agent() {
        let out = r("agent-partials-shell", json!({"part":"open","title":"T<x>","code":"AG1","agent":{"username":"boss<x>","balance":1234.5},"view":"users","usersTotal":500,"csrfToken":"c","success":["hi"]}));
        assert!(out.contains("T&lt;x&gt;") && out.contains("boss&lt;x&gt;") && out.contains("৳1,234.50") && out.contains("is-active") && out.contains("/ag/AG1/panel"));
        let out = r("agent-partials-shell", json!({"part":"close","assetVersion":"v1"}));
        assert!(out.contains("admin-ui.js?v=v1") && out.contains("</html>") && !out.contains("<!DOCTYPE"));
        let out = r("agent-user", json!({"code":"AG1","agent":{"username":"boss","balance":100},"u":{"id":7,"username":"u<x>","is_banned":false,"created_at":"2026-01-02T03:04:05.000Z","last_login":null,"coins":1000},"h":{"byTab":{"all":{"stake":100,"pnl":-5}},"items":[{"at":"2026-01-02T03:04:05.000Z","tab":"sports","title":"M<x>","stake":10,"win":0,"status":"lost"}]},"tx":[{"type":"agent_credit","amount":50,"created_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("৳1,000.00") && out.contains("bh_tab_sports") && out.contains("M&lt;x&gt;") && out.contains("agent_kind_user_credit") && out.contains("−5.00"));
        for p in ["agent/partials-shell", "agent/user"] {
            assert!(crate::partials::name_of(p).is_some());
        }
    }
}

}

pub(crate) mod night3 {
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "agent-panel" => {

let en = get(&l, "lang").as_str() == Some("en");
let list = get(&l, "users").as_array().cloned().unwrap_or_default();
let ledger = get(&l, "ledger").as_array().cloned().unwrap_or_default();
let users_total: f64 = list.iter().map(|u| js_num(Some(&json!(or(get(u, "coins"), "0"))))).fold(0.0, |a: f64, b| a + b);
let code = text(get(&l, "code"));
let base = format!("/ag/{code}/panel");
let view = get(&l, "view").as_str().unwrap_or("");
let dt = |v: Option<&Value>| if en { gb_datetime(v) } else { locale_date(v, false) };
let mut out = String::new();
out += &inc(root, &l, lang, stamp, "agent-partials-shell", json!({"part": "open", "title": t("agent_panel_title"), "usersTotal": users_total}));
out += "\n\n    ";
if truthy(get(&l, "loadError")) {
out += "\n    <div class=\"ui-alert ui-alert--danger\" role=\"alert\"><span>";
out += &(te("agent_err_generic"));
out += "</span></div>\n    ";
}
out += "\n\n";
if view == "create" {
out += "\n    <h1 class=\"ag-h1\">";
out += &(te("agent_user_create_heading"));
out += "</h1>\n    <section class=\"ui-card ui-card--pad ag-narrow\">\n      <form method=\"POST\" action=\"/ag/";
out += &(esc(&json!(code)));
out += "/users\" class=\"u-stack u-stack--sm\" autocomplete=\"off\">\n        <label class=\"ui-label\" for=\"nuUser\">";
out += &(te("agent_col_username"));
out += "</label>\n        <input id=\"nuUser\" class=\"ui-input\" type=\"text\" name=\"username\" required minlength=\"3\" maxlength=\"20\" pattern=\"[A-Za-z0-9_.]{3,20}\" autocapitalize=\"none\" spellcheck=\"false\" autocomplete=\"off\">\n        <label class=\"ui-label\" for=\"nuPass\">";
out += &(te("agent_col_password"));
out += "</label>\n        <input id=\"nuPass\" class=\"ui-input\" type=\"password\" name=\"password\" required minlength=\"8\" autocomplete=\"new-password\">\n        <label class=\"ui-label\" for=\"nuPass2\">";
out += &(te("agent_col_password_confirm"));
out += "</label>\n        <input id=\"nuPass2\" class=\"ui-input\" type=\"password\" name=\"confirmPassword\" required minlength=\"8\" autocomplete=\"new-password\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg u-mt-3\"><i class=\"fas fa-user-plus\" aria-hidden=\"true\"></i> ";
out += &(te("agent_user_create_btn"));
out += "</button>\n      </form>\n    </section>\n\n";
} else if view == "link" {
out += "\n    <h1 class=\"ag-h1\">";
out += &(te("agent_user_link"));
out += "</h1>\n    <section class=\"ui-card ui-card--pad ag-narrow\">\n      <div class=\"ag-copy\">\n        <code class=\"ag-copy__text\" id=\"agUserLink\">";
out += &(esc(get(&l, "userLink")));
out += "</code>\n        <button type=\"button\" class=\"ui-btn ui-btn--soft-brand\" data-ag-copy=\"agUserLink\" data-ag-copied=\"";
out += &(te("agent_copied"));
out += "\"><i class=\"fas fa-copy\" aria-hidden=\"true\"></i> <span>";
out += &(te("agent_copy_btn"));
out += "</span></button>\n      </div>\n      <p class=\"ag-muted u-mt-3\">";
out += &(te("agent_user_link_hint"));
out += "</p>\n    </section>\n\n";
} else if view == "history" {
out += "\n    <h1 class=\"ag-h1\">";
out += &(te("agent_nav_history"));
out += "</h1>\n    <div class=\"ui-card ag-tablecard\">\n      <div class=\"ui-table-scroll\">\n        <table class=\"ui-table ag-utable\">\n          <thead><tr><th>#</th><th>";
out += &(te("agent_col_date"));
out += "</th><th>";
out += &(te("agent_col_username"));
out += "</th>\n            <th class=\"u-num\">";
out += &(te("agent_col_given"));
out += "</th><th class=\"u-num\">";
out += &(te("agent_col_taken"));
out += "</th><th class=\"u-num\">";
out += &(te("agent_col_balance_after"));
out += "</th></tr></thead>\n          <tbody>\n            ";
if !ledger.is_empty() { for (i, lg) in ledger.iter().enumerate() {
out += "\n              <tr>\n                <td class=\"u-mono ag-sn\">";
out += &((i + 1).to_string());
out += "</td>\n                <td class=\"u-small\">";
out += &(esc(&json!(dt(lg.get("created_at")))));
out += "</td>\n                <td class=\"u-strong\">";
out += &(esc(&json!(or(get(lg, "user_username"), "—"))));
out += "</td>\n                <td class=\"u-num u-danger\">";
out += &(esc(&json!(if get(lg, "kind").as_str() == Some("user_credit") { money2(get(lg, "amount")) } else { "-".into() })));
out += "</td>\n                <td class=\"u-num u-success\">";
out += &(esc(&json!(if get(lg, "kind").as_str() == Some("user_debit") { money2(get(lg, "amount")) } else { "-".into() })));
out += "</td>\n                <td class=\"u-num\">";
out += &(esc(&json!(money2(get(lg, "balance_after")))));
out += "</td>\n              </tr>\n            ";
} } else {
out += "\n              <tr><td colspan=\"6\"><div class=\"ui-empty\">";
out += &(te("agent_ledger_empty"));
out += "</div></td></tr>\n            ";
}
out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n\n";
} else if view == "ledger" {
out += "\n    <h1 class=\"ag-h1\">";
out += &(te("agent_nav_statement"));
out += "</h1>\n    <div class=\"ui-card ag-tablecard\">\n      ";
out += &inc(root, &l, lang, stamp, "agent-statement", json!({"agentName": get(get(&l, "agent"), "username")}));
out += "\n    </div>\n\n";
} else if view == "summary" {
out += "\n    <h1 class=\"ag-h1\">";
out += &(te("agent_nav_summary"));
out += "</h1>\n    <div class=\"ag-kpis\">\n      <div class=\"ui-card ag-kpi\"><span class=\"ag-kpi__label\">";
out += &(te("agent_my_balance"));
out += "</span><strong class=\"ag-kpi__value\">";
out += &(esc(&json!(format!("৳{}", money2(get(get(&l, "agent"), "balance"))))));
out += "</strong></div>\n      <div class=\"ui-card ag-kpi\"><span class=\"ag-kpi__label\">";
out += &(te("agent_users_balance"));
out += "</span><strong class=\"ag-kpi__value\">";
out += &(esc(&json!(format!("৳{}", money2(&json!(users_total))))));
out += "</strong></div>\n      <div class=\"ui-card ag-kpi\"><span class=\"ag-kpi__label\">";
out += &(te("agent_total_from_admin"));
out += "</span><strong class=\"ag-kpi__value u-success\">";
out += &(esc(&json!(format!("৳{}", money2(get(get(&l, "totals"), "fromAdmin"))))));
out += "</strong></div>\n      <div class=\"ui-card ag-kpi\"><span class=\"ag-kpi__label\">";
out += &(te("agent_total_to_admin"));
out += "</span><strong class=\"ag-kpi__value u-danger\">";
out += &(esc(&json!(format!("৳{}", money2(get(get(&l, "totals"), "toAdmin"))))));
out += "</strong></div>\n      <div class=\"ui-card ag-kpi\"><span class=\"ag-kpi__label\">";
out += &(te("agent_users_heading"));
out += "</span><strong class=\"ag-kpi__value\">";
out += &(list.len().to_string());
out += "</strong></div>\n    </div>\n\n";
} else {
out += "\n    <div class=\"ag-listhead\">\n      <h1 class=\"ag-h1\">";
out += &(te("agent_users_heading"));
out += " <span class=\"ag-count\">";
out += &(list.len().to_string());
out += "</span></h1>\n    </div>\n    ";
if !list.is_empty() {
out += "\n    <div class=\"ui-card ag-tablecard\">\n      <div class=\"ui-table-scroll\">\n        <table class=\"ui-table ag-utable ag-actable\">\n          <thead><tr>\n            <th>#</th><th>";
out += &(te("agent_col_username"));
out += "</th><th class=\"u-num\">";
out += &(te("agent_col_balance"));
out += "</th>\n            <th>";
out += &(te("agent_credit_btn_short"));
out += "</th><th>";
out += &(te("agent_debit_btn_short"));
out += "</th><th></th>\n          </tr></thead>\n          <tbody>\n            ";
for (i, u) in list.iter().enumerate() { let u_base = format!("/ag/{code}/users/{}", js_str(u, "id"));
out += "\n            <tr";
if truthy(get(u, "is_banned")) {
out += " class=\"is-blocked\"";
}
out += ">\n              <td class=\"u-mono ag-sn\">";
out += &((i + 1).to_string());
out += "</td>\n              <td class=\"u-strong\">";
out += &(esc(get(u, "username")));
if truthy(get(u, "is_banned")) {
out += " <span class=\"ui-badge ui-badge--danger\">";
out += &(te("agent_status_blocked"));
out += "</span>";
}
out += "</td>\n              <td class=\"u-num u-strong\">";
out += &(esc(&json!(money2(get(u, "coins")))));
out += "</td>\n              <td>\n                <form method=\"POST\" action=\"";
out += &(esc(&json!(u_base)));
out += "/credit\" class=\"ag-rowform\">\n                  <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" max=\"9999999\" required inputmode=\"numeric\" placeholder=\"0\" aria-label=\"";
out += &(te("agent_col_amount"));
out += "\">\n                  <button type=\"submit\" class=\"ui-btn ui-btn--success ui-btn--sm\">";
out += &(te("agent_credit_btn_short"));
out += "</button>\n                </form>\n              </td>\n              <td>\n                <form method=\"POST\" action=\"";
out += &(esc(&json!(u_base)));
out += "/debit\" class=\"ag-rowform\">\n                  <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" max=\"9999999\" required inputmode=\"numeric\" placeholder=\"0\" aria-label=\"";
out += &(te("agent_col_amount"));
out += "\">\n                  <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--sm\">";
out += &(te("agent_debit_btn_short"));
out += "</button>\n                </form>\n              </td>\n              <td class=\"ag-rowacts\">\n                <form method=\"POST\" action=\"";
out += &(esc(&json!(u_base)));
out += "/block\" data-confirm=\"";
out += &(esc(&json!(if truthy(get(u, "is_banned")) { t("agent_user_unblock_confirm") } else { t("agent_user_block_confirm") })));
out += "\">\n                  <input type=\"hidden\" name=\"blocked\" value=\"";
out += &(esc(&json!(if truthy(get(u, "is_banned")) { "0" } else { "1" })));
out += "\">\n                  <button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--sm\">";
out += &(esc(&json!(if truthy(get(u, "is_banned")) { t("agent_unblock_btn") } else { t("agent_block_btn") })));
out += "</button>\n                </form>\n                <form method=\"POST\" action=\"";
out += &(esc(&json!(u_base)));
out += "/delete\" data-confirm=\"";
out += &(te("agent_user_delete_confirm"));
out += "\" data-confirm-danger>\n                  <button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--sm ag-del\">";
out += &(te("agent_delete_btn"));
out += "</button>\n                </form>\n              </td>\n            </tr>\n            ";
}
out += "\n          </tbody>\n        </table>\n      </div>\n    </div>\n    ";
} else {
out += "\n    <div class=\"ui-card ag-empty\">\n      <i class=\"fas fa-users\" aria-hidden=\"true\"></i>\n      <p>";
out += &(te("agent_users_empty"));
out += "</p>\n      <a class=\"ui-btn ui-btn--primary\" href=\"";
out += &(esc(&json!(base)));
out += "?view=create\"><i class=\"fas fa-user-plus\" aria-hidden=\"true\"></i> ";
out += &(te("agent_user_create_heading"));
out += "</a>\n    </div>\n    ";
}
out += "\n";
}
out += "\n\n";
out += &inc(root, &l, lang, stamp, "agent-partials-shell", json!({"part": "close"}));
out += "\n";
out
        }
        _ => String::new(),
    }
}






fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render_value(root, name, &merged(l, extra), lang, stamp)
}














#[cfg(test)]
mod tests {
    use super::*;

    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night3_agent() {
        let out = r("agent-panel", json!({"code": "AG1", "view": "home",
            "agent": {"username": "ag", "balance": 100}, "totals": {"fromAdmin": 500, "toAdmin": 50},
            "users": [{"id": 7, "username": "u<x>", "coins": 1234.5, "is_banned": true}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("1,234.50")
            && out.contains("/ag/AG1/users/7/credit"));
        let out = r("agent-panel", json!({"code": "AG1", "view": "summary",
            "agent": {"username": "ag", "balance": 100}, "totals": {"fromAdmin": 500, "toAdmin": 50},
            "users": [{"id": 7, "username": "u", "coins": 1234.5}]}));
        assert!(out.contains("৳100.00") && out.contains("৳1,234.50"));
        for p in ["agent/panel"] {
            assert!(crate::partials::name_of(p).is_some());
        }
    }
}

}
// এখনো কোনো পেজ যোগ হয়নি