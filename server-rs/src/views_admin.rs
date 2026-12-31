//! admin পেজসমূহ native Rust-এ; registration partials.rs-এ।

pub(crate) mod night1 {
//! night batch 1 admin পেজ — partials.rs থেকে সরানো, আচরণ হুবহু একই।
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                       t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "admin-announcements" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let dhaka = |v: &Value| -> String { match date_ms(Some(v)) { None => "Invalid Date".into(), Some(ms) => { let shifted = json!(ms + 6 * 3_600_000); if en { gb_datetime(Some(&shifted)) } else { locale_date(Some(&shifted), false) } } } };
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "announcements", "part": "open", "title": t("admin_title_announcements"), "active": "announcements", "pageHeader": {"phTitle": "Announcements & Broadcast", "phSubtitle": "Banner / Popup / Scrolling Notice / In-App Message"}})));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if truthy(get(&l, "error")) {
            out += "<div class=\"dz26-1\">";
            out += &(esc(get(&l, "error")));
            out += "</div>";
            }
            out += "\n      ";
            if truthy(get(&l, "created")) {
            out += "<div class=\"dz26-2\">";
            out += &(te("admin_msg_saved"));
            out += "</div>";
            }
            out += "\n\n      <div class=\"ann-form-box\">\n        <b class=\"dz26-3\">";
            out += &(te("admin_ann_create_heading"));
            out += "</b>\n        <form class=\"dz26-4\" method=\"POST\" action=\"/admin/announcements/create\">\n          <div class=\"ann-grid\">\n            <div>\n              <label class=\"ann-label\">";
            out += &(te("admin_col_type"));
            out += "</label>\n              <select class=\"ui-select\" name=\"type\" required>\n                <option value=\"banner\">";
            out += &(te("admin_ann_type_banner"));
            out += "</option>\n                <option value=\"popup\">";
            out += &(te("admin_ann_type_popup"));
            out += "</option>\n                <option value=\"scrolling\">";
            out += &(te("admin_ann_type_scrolling"));
            out += "</option>\n                <option value=\"inapp\">";
            out += &(te("admin_ann_type_broadcast"));
            out += "</option>\n              </select>\n            </div>\n            <div>\n              <label class=\"ann-label\">";
            out += &(te("admin_ann_target"));
            out += "</label>\n              <select class=\"ui-select\" name=\"target_type\" id=\"targetType\" data-toggle-target-fields required>\n                <option value=\"all\">";
            out += &(te("admin_ann_target_all"));
            out += "</option>\n                <option value=\"role\">";
            out += &(te("admin_ann_target_role"));
            out += "</option>\n                <option value=\"user\">";
            out += &(te("admin_ann_target_user"));
            out += "</option>\n              </select>\n            </div>\n          </div>\n          <div class=\"ann-grid sp12-1\" id=\"roleField\">\n            <div>\n              <label class=\"ann-label\">";
            out += &(te("admin_col_role"));
            out += "</label>\n              <select class=\"ui-select\" name=\"target_role\"><option value=\"user\">";
            out += &(te("admin_role_user"));
            out += "</option><option value=\"admin\">";
            out += &(te("admin_role_admin"));
            out += "</option></select>\n            </div>\n            <div></div>\n          </div>\n          <div class=\"ann-grid sp12-1\" id=\"userField\">\n            <div><label class=\"ann-label\">";
            out += &(te("admin_ann_target_user_id"));
            out += "</label><input class=\"ui-input\" type=\"number\" name=\"target_user_id\" placeholder=\"";
            out += &(te("admin_ph_example_1024"));
            out += "\"></div>\n            <div></div>\n          </div>\n          <div class=\"ann-grid\">\n            <div><label class=\"ann-label\">";
            out += &(te("admin_field_title_bn"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"title_bn\" placeholder=\"";
            out += &(te("admin_field_title_optional"));
            out += "\"></div>\n            <div><label class=\"ann-label\">";
            out += &(te("admin_field_title_en"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"title_en\" placeholder=\"";
            out += &(te("admin_field_title_optional"));
            out += "\"></div>\n          </div>\n          <div class=\"ann-grid\">\n            <div><label class=\"ann-label\">";
            out += &(te("admin_field_message_bn_req"));
            out += "</label><textarea class=\"ui-textarea\" name=\"message_bn\" rows=\"2\" required></textarea></div>\n            <div><label class=\"ann-label\">";
            out += &(te("admin_field_message_en"));
            out += "</label><textarea class=\"ui-textarea\" name=\"message_en\" rows=\"2\"></textarea></div>\n          </div>\n          <div class=\"ann-grid\">\n            <div><label class=\"ann-label\">";
            out += &(te("admin_field_schedule_start"));
            out += "</label><input class=\"ui-input\" type=\"datetime-local\" name=\"starts_at\"></div>\n            <div><label class=\"ann-label\">";
            out += &(te("admin_field_expire_optional"));
            out += "</label><input class=\"ui-input\" type=\"datetime-local\" name=\"expires_at\"></div>\n          </div>\n          <button type=\"submit\" class=\"ui-btn--sm sp12-2\" data-loading-label=\"";
            out += &(te("aan_creating"));
            out += "\">";
            out += &(te("admin_ann_create_btn"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"ann-table-wrap\">\n        <table class=\"ui-table ui-table--cards ann-table\">\n          <thead><tr><th>#</th><th>";
            out += &(te("admin_col_type"));
            out += "</th><th>";
            out += &(te("admin_field_message_bn"));
            out += "</th><th>";
            out += &(te("admin_ann_target"));
            out += "</th><th>";
            out += &(te("admin_col_schedule"));
            out += "</th><th>";
            out += &(te("admin_col_status"));
            out += "</th><th>";
            out += &(te("admin_col_action"));
            out += "</th></tr></thead>\n          <tbody>\n            ";
            for a in get(&l, "list").as_array().cloned().unwrap_or_default() { let a = &a;
            out += "\n            <tr>\n              <td>#";
            out += &(esc(get(a, "id")));
            out += "</td>\n              <td><span class=\"type-badge type-";
            out += &(esc(get(a, "type")));
            out += "\">";
            out += &(esc(get(a, "type")));
            out += "</span></td>\n              <td class=\"dz26-5\">";
            out += &(esc(&json!(slice_utf16(&or(get(a, "message_bn"), ""), 80))));
            out += "</td>\n              <td>";
            out += &(esc(&json!((if get(a, "target_type").as_str() == Some("all") { t("aan_all") } else { (if get(a, "target_type").as_str() == Some("role") { format!("{}{}", "Role: ".to_string(), text(get(a, "target_role"))) } else { format!("{}{}", "User #".to_string(), text(get(a, "target_user_id"))) }) }))));
            out += "</td>\n              <td class=\"dz26-6\">\n                ";
            out += &(te("aan_starts"));
            out += " ";
            out += &(esc(&json!((if truthy(get(a, "starts_at")) { dhaka(get(a, "starts_at")) } else { "-".to_string() }))));
            out += "<br>\n                ";
            out += &(te("aan_ends"));
            out += " ";
            out += &(esc(&json!((if truthy(get(a, "expires_at")) { dhaka(get(a, "expires_at")) } else { t("aan_never") }))));
            out += "\n              </td>\n              <td>\n                ";
            let expired = truthy(get(a, "expires_at")) && date_ms(Some(get(a, "expires_at"))).is_some_and(|ms| (ms as f64) < now_ms());
            out += "\n                ";
            if expired {
            out += "<span class=\"dz26-7\">";
            out += &(te("admin_status_expired"));
            out += "</span>\n                ";
            } else if truthy(get(a, "active")) {
            out += "<span class=\"status-active\">";
            out += &(te("admin_status_active"));
            out += "</span>\n                ";
            } else {
            out += "<span class=\"status-inactive\">";
            out += &(te("admin_status_inactive"));
            out += "</span>";
            }
            out += "\n              </td>\n              <td class=\"dz26-8\">\n                <form class=\"dz26-9\" method=\"POST\" action=\"/admin/announcements/";
            out += &(esc(get(a, "id")));
            out += "/toggle\">\n                  <button class=\"ui-btn--sm dz26-10\">";
            out += &(esc(&json!((if truthy(get(a, "active")) { "Disable".to_string() } else { "Enable".to_string() }))));
            out += "</button>\n                </form>\n                <form class=\"dz26-9\" method=\"POST\" action=\"/admin/announcements/";
            out += &(esc(get(a, "id")));
            out += "/expire-now\">\n                  <button class=\"ui-btn--sm dz26-11\">";
            out += &(te("admin_ann_expire_now"));
            out += "</button>\n                </form>\n                <form class=\"dz26-9\" method=\"POST\" action=\"/admin/announcements/";
            out += &(esc(get(a, "id")));
            out += "/delete\" data-confirm=\"";
            out += &(te("ant_delete_confirm"));
            out += "\">\n                  <button class=\"ui-btn--sm dz26-12\">";
            out += &(te("admin_btn_delete"));
            out += "</button>\n                </form>\n              </td>\n            </tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n\n    \n  \n  <script src=\"/js/views/admin-announcements.js\"></script>\n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")})));
            out += "\n";
            out
        }
        "admin-game-provider-setup" => {
            let source_pill = |src: &Value| -> String { match src.as_str() {
                Some("admin") => format!("<span class=\"ui-badge ui-badge--brand\">{}</span>", t("ap5_admin_panel")),
                Some("env") => format!("<span class=\"px-2 py-0.5 rounded-full text-[11px] border u-bg-subtle u-text-2 u-border\">{}</span>", t("ap5_server_env")),
                _ => format!("<span class=\"ui-badge ui-badge--warning\">{}</span>", t("ap5_empty")),
            } };
            let input_field = |f: &Value| -> String {
                let name = format!("f__{}", text(get(f, "key")));
                let base = "w-full px-3 py-2 u-r-ctl border u-border text-sm focus:ring-2";
                if truthy(get(f, "options")) {
                    let mut s = format!("<select name=\"{}\" class=\"ui-select {base}\" data-suggested=\"{}\">", esc_html_q(&json!(name)), esc_html_q(get(f, "suggested")));
                    s += &format!("<option value=\"\">{}</option>", t("ap5_default"));
                    for o in get(f, "options").as_array().cloned().unwrap_or_default() {
                        s += &format!("<option value=\"{}\"{}>{}</option>", esc_html_q(&o), if strict_eq(Some(get(f, "value")), Some(&o)) { " selected" } else { "" }, esc_html_q(&o));
                    }
                    s += "</select>"; return s;
                }
                if get(f, "type").as_str() == Some("textarea") {
                    return format!("<textarea name=\"{}\" rows=\"3\" class=\"ui-textarea {base} font-mono\" data-suggested=\"{}\" placeholder=\"{}\">{}</textarea>", esc_html_q(&json!(name)), esc_html_q(get(f, "suggested")), esc_html_q(get(f, "hint")), esc_html_q(get(f, "value")));
                }
                if truthy(get(f, "secret")) {
                    return format!("<input type=\"password\" autocomplete=\"new-password\" name=\"{}\" class=\"ui-input {base} font-mono\" placeholder=\"{}\">", esc_html_q(&json!(name)), esc_html_q(&json!(if truthy(get(f, "masked")) { format!("{} — leave empty to keep", text(get(f, "masked"))) } else { "not set".to_string() })));
                }
                format!("<input type=\"text\" name=\"{}\" value=\"{}\" class=\"ui-input {base} font-mono\" data-suggested=\"{}\" placeholder=\"{}\">", esc_html_q(&json!(name)), esc_html_q(get(f, "value")), esc_html_q(get(f, "suggested")), esc_html_q(&json!(or(get(f, "hint"), &text(get(f, "suggested"))))))
            };
            let mut body = String::new();
            body += "\n<div class=\"max-w-5xl mx-auto\">\n\n  ";
            body += &(get(&l, "success").as_array().cloned().unwrap_or_default().iter().map(|m| format!("{}{}", "<div class=\"ui-alert ui-alert--success mb-4\">".to_string(), format!("{}{}", esc_html_q(m), "</div>".to_string()))).collect::<String>());
            body += "\n  ";
            body += &(get(&l, "error").as_array().cloned().unwrap_or_default().iter().map(|m| format!("{}{}", "<div class=\"ui-alert ui-alert--danger mb-4\">".to_string(), format!("{}{}", esc_html_q(m), "</div>".to_string()))).collect::<String>());
            body += "\n\n  <div class=\"flex items-center justify-between mb-5\">\n    <div>\n      <p class=\"text-sm u-text-2 mt-1\">\n        ";
            body += &(t("ap5_enter_each_product_s_merchant_code_and_k"));
            body += "\n      </p>\n    </div>\n    <a href=\"/admin/games/providers\" class=\"text-sm u-brand hover:underline whitespace-nowrap\">";
            body += &(t("ap5_providers"));
            body += "</a>\n  </div>\n\n  ";
            body += &(get(&l, "providers").as_array().cloned().unwrap_or_default().iter().map(|p| { let mut _s = String::new(); _s += "\n  <form method=\"POST\" action=\"/admin/games/providers/setup\" class=\"ui-card p-5 mb-6\" data-provider-form>\n    <input type=\"hidden\" name=\"_csrf\" value=\""; _s += &(esc_html_q(&json!((if truthy(get(&l, "csrfToken")) { text(get(&l, "csrfToken")) } else { "".to_string() })))); _s += "\">\n    <div class=\"flex flex-wrap items-start justify-between gap-3 mb-3\">\n      <div>\n        <h2 class=\"text-base font-semibold u-text-1\">"; _s += &(esc_html_q(get(p, "label"))); _s += "</h2>\n        <p class=\"text-xs u-text-2 mt-1\">"; _s += &(esc_html_q(&json!((if truthy(get(p, "note")) { text(get(p, "note")) } else { "".to_string() })))); _s += "</p>\n      </div>\n      "; _s += &((if get(p, "problems").as_array().map_or(0, |a| a.len()) > 0 { format!("{}{}", "<span class=\"px-2 py-1 rounded-full text-xs border u-bg-subtle u-text-2 u-border\">".to_string(), format!("{}{}", t("ap5_off"), "</span>".to_string())) } else { format!("{}{}", "<span class=\"ui-badge ui-badge--success\">".to_string(), format!("{}{}", t("ap5_configured_live_in_lobby"), "</span>".to_string())) })); _s += "\n    </div>\n\n    "; _s += &((if get(p, "problems").as_array().map_or(0, |a| a.len()) > 0 { format!("{}{}", "<ul class=\"mb-4 px-4 py-3 u-bg-warning-soft border u-border-warning u-warning u-r-ctl text-xs list-disc list-inside\">".to_string(), format!("{}{}", get(p, "problems").as_array().cloned().unwrap_or_default().iter().map(|x| format!("{}{}", "<li>".to_string(), format!("{}{}", esc_html_q(x), "</li>".to_string()))).collect::<String>(), "</ul>".to_string())) } else { "".to_string() })); _s += "\n\n    "; _s += &((if truthy(get(p, "callbackUrl")) { format!("{}{}", "<div class=\"mb-4 px-4 py-3 u-bg-subtle border u-border u-r-ctl text-xs u-text-2\">".to_string(), format!("{}{}", t("ap5_single_wallet_callback_url"), format!("{}{}", " <code class=\"font-mono u-text-1\">".to_string(), format!("{}{}", esc_html_q(get(p, "callbackUrl")), "</code></div>".to_string())))) } else { "".to_string() })); _s += "\n\n    <div class=\"grid md:grid-cols-2 gap-4\">\n      "; _s += &(get(p, "fields").as_array().cloned().unwrap_or_default().iter().map(|f| { let mut _s = String::new(); _s += "\n      <label class=\"block "; _s += &((if get(f, "type").as_str() == Some("textarea") { "md:col-span-2".to_string() } else { "".to_string() })); _s += "\">\n        <span class=\"flex items-center justify-between text-xs font-medium u-text-2 mb-1\">\n          <span>"; _s += &(esc_html_q(get(f, "label"))); _s += " <span class=\"u-text-2 font-mono\">"; _s += &(esc_html_q(get(f, "key"))); _s += "</span></span>\n          "; _s += &(source_pill(get(f, "source"))); _s += "\n        </span>\n        "; _s += &(input_field(f)); _s += "\n        "; _s += &((if truthy(get(f, "keyStatus")) { format!("{}{}", "<span class=\"block mt-1\" data-key-status=\"".to_string(), format!("{}{}", text(get(f, "keyStatus")), format!("{}{}", "\">".to_string(), format!("{}{}", (if get(f, "keyStatus").as_str() == Some("ok") { format!("{}{}", "<span class=\"ui-badge ui-badge--success\">".to_string(), format!("{}{}", t("ap5_key_ok"), "</span>".to_string())) } else { format!("{}{}", "<span class=\"ui-badge ui-badge--danger\">".to_string(), format!("{}{}", t("ap5_key_unreadable"), "</span>".to_string())) }), "</span>".to_string())))) } else { "".to_string() })); _s += "\n        "; _s += &((if (truthy(get(f, "secret")) && (get(f, "source").as_str() == Some("admin") || truthy(get(f, "keyStatus")))) { format!("{}{}", "<span class=\"flex items-center gap-1 mt-1 text-[11px] u-text-2\"><input type=\"checkbox\" name=\"clear__".to_string(), format!("{}{}", esc_html_q(get(f, "key")), format!("{}{}", "\" value=\"1\"> ".to_string(), format!("{}{}", t("ap5_remove_saved_value"), "</span>".to_string())))) } else { "".to_string() })); _s += "\n      </label>"; _s }).collect::<String>()); _s += "\n    </div>\n\n    <div class=\"flex flex-wrap items-center gap-3 mt-5\">\n      <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\""; _s += &(t("ap5_2fa_code")); _s += "\" aria-label=\"2FA\" class=\"ui-input w-36 font-mono\">\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\">"; _s += &(t("ap5_save")); _s += " "; _s += &(esc_html_q(get(p, "label"))); _s += "</button>\n      <button type=\"button\" data-fill-suggested class=\"ui-btn ui-btn--secondary\">"; _s += &(t("ap5_fill_from_db_260908")); _s += "</button>\n      <a href=\""; _s += &(esc_html_q(get(p, "healthUrl"))); _s += "\" target=\"_blank\" rel=\"noopener\" class=\"text-sm u-brand hover:underline\">"; _s += &(t("ap5_health_check")); _s += "</a>\n    </div>\n  </form>"; _s }).collect::<String>());
            body += "\n\n</div>\n<script src=\"/js/admin-provider-setup.js\"></script>\n";
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "gameProviderSetup", "title": t("ap5_provider_setup"), "active": "games", "body": body}));
            format!("\n{out}\n")
        }
        "admin-payment-methods" => {
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "payment-methods", "part": "open", "title": t("admin_payment_methods_title"), "active": "payment-methods", "pageHeader": {"phTitle": t("admin_payment_methods_title"), "phSubtitle": t("admin_payment_methods_subtitle")}})));
            out += "\n  \n    \n    \n      \n      \n\n      <!-- নতুন অ্যাকাউন্ট যোগ -->\n      <div class=\"ui-card dz30-1\">\n        <div class=\"dz30-2\">\n          <i class=\"fas fa-plus-circle dz30-3\"></i> ";
            out += &(te("add_payment_method"));
            out += "\n        </div>\n        <form method=\"POST\" action=\"/payment/admin/payment-methods\" class=\"pm-form\" data-pm-form>\n          <div class=\"pm-field\">\n            <label for=\"pmMethod\">";
            out += &(te("payment_method_label"));
            out += "</label>\n            <select class=\"ui-select pm-input\" id=\"pmMethod\" name=\"method\" required>\n              ";
            for m in get(&l, "methodKeys").as_array().cloned().unwrap_or_default() { let m = &m;
            out += "\n                <option value=\"";
            out += &(esc(m));
            out += "\">";
            out += &(esc(m));
            out += "</option>\n              ";
            }
            out += "\n            </select>\n          </div>\n          <div class=\"pm-field\">\n            <label for=\"pmAccount\">";
            out += &(te("account_number_label"));
            out += "</label>\n            <input class=\"ui-input pm-input pm-account\" id=\"pmAccount\" type=\"text\" name=\"account_number\"\n                   inputmode=\"numeric\" autocomplete=\"off\" placeholder=\"01XXXXXXXXX\" required>\n          </div>\n          <div class=\"pm-field\">\n            <label for=\"pmAccountType\">";
            out += &(te("account_type_label"));
            out += "</label>\n            <select class=\"ui-select pm-input\" id=\"pmAccountType\" name=\"account_type\">\n              <option value=\"personal\">";
            out += &(te("account_type_personal"));
            out += "</option>\n              <option value=\"agent\">";
            out += &(te("account_type_agent"));
            out += "</option>\n              <option value=\"merchant\">";
            out += &(te("account_type_merchant"));
            out += "</option>\n            </select>\n          </div>\n          <div class=\"pm-field\">\n            <label for=\"pmStatus\">";
            out += &(te("status_label"));
            out += "</label>\n            <select class=\"ui-select pm-input\" id=\"pmStatus\" name=\"status\">\n              <option value=\"active\">";
            out += &(te("status_active"));
            out += "</option>\n              <option value=\"inactive\">";
            out += &(te("status_inactive"));
            out += "</option>\n            </select>\n          </div>\n          <div class=\"pm-field\">\n            <button class=\"ui-btn btn-blue dz30-4\" type=\"submit\"><i class=\"fas fa-save\"></i> ";
            out += &(te("save"));
            out += "</button>\n          </div>\n        </form>\n        <p class=\"pm-note\">";
            out += &(te("payment_methods_display_only_note"));
            out += "</p>\n      </div>\n\n      <!-- ফিল্টার -->\n      <div class=\"ui-card dz30-5\">\n        <form method=\"GET\" action=\"/payment/admin/payment-methods\" class=\"pm-filters\">\n          <div class=\"pm-field\">\n            <label for=\"fMethod\">";
            out += &(te("payment_method_label"));
            out += "</label>\n            <select class=\"ui-select pm-input\" id=\"fMethod\" name=\"method\">\n              <option value=\"\">";
            out += &(te("all_label"));
            out += "</option>\n              ";
            for m in get(&l, "methodKeys").as_array().cloned().unwrap_or_default() { let m = &m;
            out += "\n                <option value=\"";
            out += &(esc(m));
            out += "\" ";
            out += &(esc(&json!((if strict_eq(l.get("filterMethod"), Some(m)) { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(esc(m));
            out += "</option>\n              ";
            }
            out += "\n            </select>\n          </div>\n          <div class=\"pm-field\">\n            <label for=\"fStatus\">";
            out += &(te("status_label"));
            out += "</label>\n            <select class=\"ui-select pm-input\" id=\"fStatus\" name=\"status\">\n              <option value=\"\">";
            out += &(te("all_label"));
            out += "</option>\n              <option value=\"active\" ";
            out += &(esc(&json!((if get(&l, "filterStatus").as_str() == Some("active") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("status_active"));
            out += "</option>\n              <option value=\"inactive\" ";
            out += &(esc(&json!((if get(&l, "filterStatus").as_str() == Some("inactive") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("status_inactive"));
            out += "</option>\n            </select>\n          </div>\n          <button class=\"ui-btn btn-ghost\" type=\"submit\"><i class=\"fas fa-filter\"></i> ";
            out += &(te("filter_label"));
            out += "</button>\n        </form>\n      </div>\n\n      <!-- তালিকা -->\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\"><i class=\"fas fa-money-check-dollar\"></i> ";
            out += &(te("admin_payment_methods_title"));
            out += "</div>\n        ";
            if (!(truthy(get(&l, "methods"))) || get(&l, "methods").as_array().map_or(0, |a| a.len()) == 0) {
            out += "\n          <div class=\"ui-empty dz30-6\">\n            ";
            out += &(te("no_payment_methods"));
            out += "\n          </div>\n        ";
            } else {
            out += "\n          <div class=\"pm-table-wrap\">\n            <table class=\"ui-table ui-table--cards\">\n              <thead>\n                <tr>\n                  <th>";
            out += &(te("payment_method_label"));
            out += "</th>\n                  <th>";
            out += &(te("account_number_label"));
            out += "</th>\n                  <th>";
            out += &(te("account_type_label"));
            out += "</th>\n                  <th>";
            out += &(te("status_label"));
            out += "</th>\n                  <th>";
            out += &(te("updated_label"));
            out += "</th>\n                  <th>";
            out += &(te("actions_label"));
            out += "</th>\n                </tr>\n              </thead>\n              <tbody>\n                ";
            for m in get(&l, "methods").as_array().cloned().unwrap_or_default() { let m = &m;
            out += "\n                  <tr>\n                    <td>";
            out += &(esc(get(m, "method")));
            out += "</td>\n                    <td class=\"pm-account\">";
            out += &(esc(get(m, "account_number")));
            out += "</td>\n                    <td>\n                      <span class=\"ui-badge ";
            out += &(esc(&json!((if get(m, "account_type").as_str() == Some("agent") { "badge-blue".to_string() } else { "badge-gray".to_string() }))));
            out += "\">\n                        ";
            out += &(esc(&json!(t(&format!("{}{}", "account_type_", text(get(m, "account_type")))))));
            out += "\n                      </span>\n                    </td>\n                    <td>\n                      ";
            if get(m, "status").as_str() == Some("active") {
            out += "\n                        <span class=\"ui-badge ui-badge--success\">";
            out += &(te("status_active"));
            out += "</span>\n                      ";
            } else {
            out += "\n                        <span class=\"ui-badge ui-badge--warning\">";
            out += &(te("status_inactive"));
            out += "</span>\n                      ";
            }
            out += "\n                    </td>\n                    <td>";
            out += &(esc(&json!((if truthy(get(m, "updated_at")) { iso_time(get(m, "updated_at")).chars().take(16).collect::<String>().replace('T', " ") } else { "-".to_string() }))));
            out += "</td>\n                    <td>\n                      <div class=\"pm-actions\">\n                        <button type=\"button\" class=\"ui-btn btn-ghost\" data-pm-edit=\"";
            out += &(esc(get(m, "id")));
            out += "\"\n                                aria-expanded=\"false\" aria-controls=\"pm-edit-";
            out += &(esc(get(m, "id")));
            out += "\">\n                          <i class=\"fas fa-pen\"></i> ";
            out += &(te("edit_label"));
            out += "\n                        </button>\n                        <form method=\"POST\" action=\"/payment/admin/payment-methods/";
            out += &(esc(get(m, "id")));
            out += "/status\" data-pm-form>\n                          <input type=\"hidden\" name=\"status\" value=\"";
            out += &(esc(&json!((if get(m, "status").as_str() == Some("active") { "inactive".to_string() } else { "active".to_string() }))));
            out += "\">\n                          ";
            if get(m, "status").as_str() == Some("active") {
            out += "\n                            <button class=\"ui-btn btn-amber\" type=\"submit\"><i class=\"fas fa-pause\"></i> ";
            out += &(te("disable_label"));
            out += "</button>\n                          ";
            } else {
            out += "\n                            <button class=\"ui-btn ui-btn--soft-success\" type=\"submit\"><i class=\"fas fa-play\"></i> ";
            out += &(te("enable_label"));
            out += "</button>\n                          ";
            }
            out += "\n                        </form>\n                        <form method=\"POST\" action=\"/payment/admin/payment-methods/";
            out += &(esc(get(m, "id")));
            out += "/delete\"\n                              data-pm-form data-pm-confirm=\"";
            out += &(te("confirm_delete_payment_method"));
            out += "\">\n                          <button class=\"ui-btn ui-btn--soft-danger\" type=\"submit\"><i class=\"fas fa-trash\"></i> ";
            out += &(te("delete_label"));
            out += "</button>\n                        </form>\n                      </div>\n                    </td>\n                  </tr>\n                  <tr class=\"pm-edit-row\" id=\"pm-edit-";
            out += &(esc(get(m, "id")));
            out += "\">\n                    <td colspan=\"6\">\n                      <form method=\"POST\" action=\"/payment/admin/payment-methods/";
            out += &(esc(get(m, "id")));
            out += "/update\" class=\"pm-form\" data-pm-form>\n                        <div class=\"pm-field\">\n                          <label for=\"editMethod";
            out += &(esc(get(m, "id")));
            out += "\">";
            out += &(te("payment_method_label"));
            out += "</label>\n                          <select class=\"ui-select pm-input\" id=\"editMethod";
            out += &(esc(get(m, "id")));
            out += "\" name=\"method\">\n                            ";
            for k in get(&l, "methodKeys").as_array().cloned().unwrap_or_default() { let k = &k;
            out += "\n                              <option value=\"";
            out += &(esc(k));
            out += "\" ";
            out += &(esc(&json!((if strict_eq(Some(get(m, "method")), Some(k)) { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(esc(k));
            out += "</option>\n                            ";
            }
            out += "\n                          </select>\n                        </div>\n                        <div class=\"pm-field\">\n                          <label for=\"editAccount";
            out += &(esc(get(m, "id")));
            out += "\">";
            out += &(te("account_number_label"));
            out += "</label>\n                          <input class=\"ui-input pm-input pm-account\" id=\"editAccount";
            out += &(esc(get(m, "id")));
            out += "\" type=\"text\"\n                                 name=\"account_number\" value=\"";
            out += &(esc(get(m, "account_number")));
            out += "\" autocomplete=\"off\" required>\n                        </div>\n                        <div class=\"pm-field\">\n                          <label for=\"editAccountType";
            out += &(esc(get(m, "id")));
            out += "\">";
            out += &(te("account_type_label"));
            out += "</label>\n                          <select class=\"ui-select pm-input\" id=\"editAccountType";
            out += &(esc(get(m, "id")));
            out += "\" name=\"account_type\">\n                            <option value=\"personal\" ";
            out += &(esc(&json!((if get(m, "account_type").as_str() == Some("personal") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("account_type_personal"));
            out += "</option>\n                            <option value=\"agent\" ";
            out += &(esc(&json!((if get(m, "account_type").as_str() == Some("agent") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("account_type_agent"));
            out += "</option>\n                            <option value=\"merchant\" ";
            out += &(esc(&json!((if get(m, "account_type").as_str() == Some("merchant") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("account_type_merchant"));
            out += "</option>\n                          </select>\n                        </div>\n                        <div class=\"pm-field\">\n                          <label for=\"editStatus";
            out += &(esc(get(m, "id")));
            out += "\">";
            out += &(te("status_label"));
            out += "</label>\n                          <select class=\"ui-select pm-input\" id=\"editStatus";
            out += &(esc(get(m, "id")));
            out += "\" name=\"status\">\n                            <option value=\"active\" ";
            out += &(esc(&json!((if get(m, "status").as_str() == Some("active") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("status_active"));
            out += "</option>\n                            <option value=\"inactive\" ";
            out += &(esc(&json!((if get(m, "status").as_str() == Some("inactive") { "selected".to_string() } else { "".to_string() }))));
            out += ">";
            out += &(te("status_inactive"));
            out += "</option>\n                          </select>\n                        </div>\n                        <div class=\"pm-field pm-actions\">\n                          <button class=\"ui-btn btn-blue\" type=\"submit\"><i class=\"fas fa-check\"></i> ";
            out += &(te("update_label"));
            out += "</button>\n                          <button class=\"ui-btn btn-ghost\" type=\"button\" data-pm-cancel=\"";
            out += &(esc(get(m, "id")));
            out += "\">";
            out += &(te("cancel_label"));
            out += "</button>\n                        </div>\n                      </form>\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              </tbody>\n            </table>\n          </div>\n        ";
            }
            out += "\n      </div>\n    \n  \n\n  <script src=\"/js/views/admin-payment-methods.js\"></script>\n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")})));
            out += "\n";
            out
        }
        "admin-queue-jobs" => {
            let fmt_date = |v: &Value| -> String { if truthy(v) { us_date(Some(v), true) } else { "-".to_string() } };
            let status_badge = |status: &Value| -> String {
                let cls = match status.as_str() { Some("processing") => "u-bg-brand-soft u-brand", Some("completed") => "u-bg-success-soft u-success", Some("failed") => "u-bg-danger-soft u-danger", _ => "u-bg-elevated u-text-2" };
                format!("<span class=\"px-2.5 py-1 text-xs font-bold rounded-full {cls}\">{}</span>", esc_html_q(&json!(or(status, "").to_uppercase())))
            };
            let job_row = |j: &Value| -> String {
                let retry_btn = if get(j, "status").as_str() == Some("failed") {
                    format!("<form class=\"js1\" method=\"POST\" action=\"/admin/queue-jobs/{}/retry\"><button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--sm\">{}</button></form>", text(get(j, "id")), t("ap5_retry"))
                } else { "<span class=\"text-xs u-text-2\">-</span>".to_string() };
                let payload_preview = match j.get("payload") {
                    None => String::new(),
                    Some(Value::String(s)) => serde_json::from_str::<Value>(s).map(|v| esc_html_q(&json!(slice_utf16(&js_json(&v), 80)))).unwrap_or_default(),
                    Some(v) => esc_html_q(&json!(slice_utf16(&js_json(v), 80))),
                };
                format!("<tr class=\"align-top\"><td class=\"is-muted\">#{}</td><td class=\"\"><span class=\"ui-badge ui-badge--brand\">{}</span></td><td class=\"font-mono max-w-xs truncate is-muted u-mono\" title=\"{payload_preview}\">{payload_preview}</td><td class=\"\">{}</td><td class=\"is-muted\">{} / {}</td><td class=\"max-w-xs truncate u-danger\" title=\"{}\">{}</td><td class=\"is-muted\">{}</td><td class=\"text-center is-center\">{retry_btn}</td></tr>",
                    text(get(j, "id")), esc_html_q(get(j, "type")), status_badge(get(j, "status")), text(get(j, "attempts")), text(get(j, "max_attempts")),
                    esc_html_q(&json!(or(get(j, "last_error"), ""))), esc_html_q(&json!(or(get(j, "last_error"), "-"))), fmt_date(get(j, "created_at")))
            };
            let rows: String = { let r: String = get(&l, "jobs").as_array().cloned().unwrap_or_default().iter().map(|j| job_row(j)).collect();
                if r.is_empty() { format!("<tr><td colspan=\"8\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aqj_no_jobs")) } else { r } };
            let f = if truthy(get(&l, "filters")) { get(&l, "filters").clone() } else { json!({}) };
            let s = if truthy(get(&l, "stats")) { get(&l, "stats").clone() } else { json!({"pending": 0, "processing": 0, "completed": 0, "failed": 0, "deadLetter": 0}) };
            let q_status = if truthy(get(&l, "queueStatus")) { get(&l, "queueStatus").clone() } else { json!({"enabled": false, "running": false, "registeredTypes": []}) };
            let h = if truthy(get(&l, "health")) { get(&l, "health").clone() } else { json!({"level": "warning", "issues": [], "stalledJobs": 0, "oldestPendingAgeSec": 0}) };
            let hb = match get(&h, "level").as_str() {
                Some("healthy") => json!({"cls": "u-bg-success-soft u-success", "icon": "fa-circle-check", "label": t("ap5_healthy")}),
                Some("error") => json!({"cls": "u-bg-danger-soft u-danger", "icon": "fa-circle-xmark", "label": t("ap5_error")}),
                _ => json!({"cls": "u-bg-warning-soft u-warning", "icon": "fa-triangle-exclamation", "label": t("ap5_warning")}),
            };
            let type_rows: String = { let r: String = get(&l, "statsByType").as_array().cloned().unwrap_or_default().iter().map(|row|
                format!("<tr class=\"\"><td class=\"u-brand u-strong\">{}</td><td class=\"is-muted\">{}</td><td class=\"u-brand\">{}</td><td class=\"u-success\">{}</td><td class=\"u-danger\">{}</td><td class=\"is-muted\">{}</td></tr>",
                    esc_html_q(get(row, "type")), text(get(row, "pending")), text(get(row, "processing")), text(get(row, "completed")), text(get(row, "failed")),
                    if truthy(get(row, "avgDurationMs")) { format!("{} ms", text(get(row, "avgDurationMs"))) } else { "-".to_string() })).collect();
                if r.is_empty() { format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("ash_no_data")) } else { r } };
            let throughput_total: f64 = get(&l, "throughput").as_array().cloned().unwrap_or_default().iter().map(|b| js_num(Some(get(b, "completed"))) + js_num(Some(get(b, "failed")))).sum();
            let mut body = String::new();
            body += "\n<div class=\"max-w-7xl mx-auto space-y-6\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <h1 class=\"text-2xl font-semibold u-text-1\">";
            body += &(t("ap5_background_job_queue"));
            body += "</h1>\n            <p class=\"u-text-2 mt-1 text-sm\">";
            body += &(t("aqj_subtitle"));
            body += "</p>\n        </div>\n        <div class=\"flex items-center gap-3\">\n            <a href=\"/admin/queue-dlq\" class=\"ui-btn ui-btn--secondary\">\n                <i class=\"fas fa-skull-crossbones mr-1\"></i>";
            body += &(t("ap5_dead_letter_queue"));
            body += " ";
            body += &((if truthy(get(&s, "deadLetter")) { format!("{}{}", "(".to_string(), format!("{}{}", text(get(&s, "deadLetter")), ")".to_string())) } else { "".to_string() }));
            body += "\n            </a>\n            <span class=\"px-4 py-2 u-r-card text-sm font-semibold ";
            body += &((if truthy(get(&q_status, "running")) { "u-bg-success-soft u-success".to_string() } else { "u-bg-danger-soft u-danger".to_string() }));
            body += "\">\n                <i class=\"fas fa-power-off mr-1\"></i>";
            body += &(t("aqj_worker"));
            body += " ";
            body += &((if truthy(get(&q_status, "running")) { t("aqj_running") } else { (if truthy(get(&q_status, "enabled")) { t("aqj_stopped") } else { t("aqj_disabled") }) }));
            body += "\n            </span>\n        </div>\n    </div>\n\n    <div class=\"ui-card p-5 flex items-center justify-between flex-wrap gap-3\">\n        <div class=\"flex items-center gap-3\">\n            <span class=\"px-3 py-1.5 u-r-ctl text-sm font-bold ";
            body += &(text(get(&hb, "cls")));
            body += "\"><i class=\"fas ";
            body += &(text(get(&hb, "icon")));
            body += " mr-1\"></i>";
            body += &(text(get(&hb, "label")));
            body += "</span>\n            <span class=\"text-sm u-text-2\">";
            body += &(t("ap5_queue_health_status"));
            body += "</span>\n        </div>\n        <div class=\"text-xs u-text-2\">";
            body += &(t("ap5_stalled"));
            body += " <b class=\"u-text-2\">";
            body += &((if truthy(get(&h, "stalledJobs")) { text(get(&h, "stalledJobs")) } else { "0".to_string() }));
            body += "</b> ";
            body += &(t("ap5_oldest_pending"));
            body += " <b class=\"u-text-2\">";
            body += &(num_str(((if truthy(get(&h, "oldestPendingAgeSec")) { js_num(Some(get(&h, "oldestPendingAgeSec"))) } else { 0.0 }) / 60.0).round()));
            body += "m</b> ";
            body += &(t("ap5_last_tick"));
            body += " <b class=\"u-text-2\">";
            body += &((if truthy(get(&h, "lastTickAt")) { fmt_date(get(&h, "lastTickAt")) } else { "-".to_string() }));
            body += "</b></div>\n    </div>\n    ";
            body += &((if (truthy(get(&h, "issues")) && get(&h, "issues").as_array().map_or(0, |a| a.len()) > 0) { format!("{}{}", "<div class=\"u-bg-warning-soft border u-border-warning u-warning text-sm px-5 py-3 u-r-card space-y-1\">".to_string(), format!("{}{}", get(&h, "issues").as_array().cloned().unwrap_or_default().iter().map(|i| format!("{}{}", "<div><i class=\"fas fa-triangle-exclamation mr-2\"></i>".to_string(), format!("{}{}", esc_html_q(i), "</div>".to_string()))).collect::<String>(), "</div>".to_string())) } else { "".to_string() }));
            body += "\n\n    <div class=\"grid grid-cols-2 md:grid-cols-5 gap-4\">\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            body += &(t("ap5_pending"));
            body += "</div><div class=\"text-2xl font-bold u-text-1 mt-1\">";
            body += &((if truthy(get(&s, "pending")) { text(get(&s, "pending")) } else { "0".to_string() }));
            body += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            body += &(t("ap5_processing"));
            body += "</div><div class=\"text-2xl font-bold u-brand mt-1\">";
            body += &((if truthy(get(&s, "processing")) { text(get(&s, "processing")) } else { "0".to_string() }));
            body += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            body += &(t("ap5_completed"));
            body += "</div><div class=\"text-2xl font-bold u-success mt-1\">";
            body += &((if truthy(get(&s, "completed")) { text(get(&s, "completed")) } else { "0".to_string() }));
            body += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            body += &(t("ap5_failed"));
            body += "</div><div class=\"text-2xl font-bold u-danger mt-1\">";
            body += &((if truthy(get(&s, "failed")) { text(get(&s, "failed")) } else { "0".to_string() }));
            body += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            body += &(t("ap5_dead_letter"));
            body += "</div><div class=\"text-2xl font-bold u-text-1 mt-1\">";
            body += &((if truthy(get(&s, "deadLetter")) { text(get(&s, "deadLetter")) } else { "0".to_string() }));
            body += "</div></div>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <div class=\"px-6 py-4 border-b u-border flex items-center justify-between\">\n            <h2 class=\"text-sm font-semibold u-text-1\">";
            body += &(t("aqj_breakdown"));
            body += "</h2>\n            <span class=\"text-xs u-text-2\">";
            body += &(js_replace(&t("aqj_processed_24h"), "{n}", &num_str(throughput_total)));
            body += "</span>\n        </div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_type"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_pending"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_processing"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_completed"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_failed"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_avg_duration"));
            body += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
            body += &(type_rows.clone());
            body += "</tbody>\n        </table>\n    </div>\n\n    <form method=\"GET\" action=\"/admin/queue-jobs\" class=\"flex flex-wrap gap-3\">\n        <select name=\"status\" class=\"ui-select\">\n            <option value=\"\">";
            body += &(t("ash_all_status"));
            body += "</option>\n            <option value=\"pending\" ";
            body += &((if get(&f, "status").as_str() == Some("pending") { "selected".to_string() } else { "".to_string() }));
            body += ">";
            body += &(t("ap5_pending"));
            body += "</option>\n            <option value=\"processing\" ";
            body += &((if get(&f, "status").as_str() == Some("processing") { "selected".to_string() } else { "".to_string() }));
            body += ">";
            body += &(t("ap5_processing"));
            body += "</option>\n            <option value=\"completed\" ";
            body += &((if get(&f, "status").as_str() == Some("completed") { "selected".to_string() } else { "".to_string() }));
            body += ">";
            body += &(t("ap5_completed"));
            body += "</option>\n            <option value=\"failed\" ";
            body += &((if get(&f, "status").as_str() == Some("failed") { "selected".to_string() } else { "".to_string() }));
            body += ">";
            body += &(t("ap5_failed"));
            body += "</option>\n        </select>\n        <select name=\"type\" class=\"ui-select\">\n            <option value=\"\">";
            body += &(t("ash_all_types"));
            body += "</option>\n            ";
            body += &(get(&l, "types").as_array().cloned().unwrap_or_default().iter().map(|type_| format!("{}{}", "<option value=\"".to_string(), format!("{}{}", esc_html_q(type_), format!("{}{}", "\" ".to_string(), format!("{}{}", (if strict_eq(Some(get(&f, "type")), Some(type_)) { "selected".to_string() } else { "".to_string() }), format!("{}{}", ">".to_string(), format!("{}{}", esc_html_q(type_), "</option>".to_string()))))))).collect::<String>());
            body += "\n        </select>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            body += &(t("ash_filter"));
            body += "</button>\n        ";
            body += &((if (truthy(get(&f, "status")) || truthy(get(&f, "type"))) { format!("{}{}", "<a href=\"/admin/queue-jobs\" class=\"ui-btn ui-btn--secondary\">".to_string(), format!("{}{}", t("ash_reset"), "</a>".to_string())) } else { "".to_string() }));
            body += "\n        ";
            body += &((if js_num(Some(get(&s, "failed"))) > 0.0 { { let mut _s = String::new(); _s += "\n        <form method=\"POST\" action=\"/admin/queue-jobs/retry-all\" data-confirm=\""; _s += &(t("aqj_retry_all_confirm")); _s += "\" class=\"ml-auto\">\n            "; _s += &((if truthy(get(&f, "type")) { format!("{}{}", "<input type=\"hidden\" name=\"type\" value=\"".to_string(), format!("{}{}", esc_html_q(get(&f, "type")), "\">".to_string())) } else { "".to_string() })); _s += "\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger\"><i class=\"fas fa-rotate-right mr-1\"></i>"; _s += &(t("aqj_retry_all")); _s += "</button>\n        </form>"; _s } } else { "".to_string() }));
            body += "\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">ID</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_type"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_payload"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_status"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_attempts"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_last_error"));
            body += "</th>\n                    <th class=\"text-left is-muted\">";
            body += &(t("ap5_created"));
            body += "</th>\n                    <th class=\"text-center is-center is-muted\">";
            body += &(t("ap5_actions"));
            body += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
            body += &(rows.clone());
            body += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3\">\n        ";
            body += &((if js_num(Some(get(&l, "page"))) > 1.0 { format!("<a href=\"/admin/queue-jobs?page={}\" class=\"ui-btn ui-btn--secondary\">← {}</a>", num_str(js_num(Some(get(&l, "page"))) - 1.0), t("ash_prev_page")) } else { String::new() }));
            body += "\n        <span class=\"px-4 py-2 text-sm u-text-2\">";
            body += &(js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &text(get(&l, "page"))), "{pages}", &text(get(&l, "totalPages"))));
            body += "</span>\n        ";
            body += &((if js_num(Some(get(&l, "page"))) < js_num(Some(get(&l, "totalPages"))) { format!("<a href=\"/admin/queue-jobs?page={}\" class=\"ui-btn ui-btn--secondary\">{} →</a>", num_str(js_num(Some(get(&l, "page"))) + 1.0), t("ash_next_page")) } else { String::new() }));
            body += "\n    </div>\n</div>\n";
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "queue-jobs", "title": t("ap5_job_queue"), "active": "queue-jobs", "body": body}));
            format!("\n{out}\n")
        }
        _ => String::new(),
    }
}

// partials.rs-এর helper-এর নকল (ওই ফাইল না ছুঁয়ে); inc/admin_layout super::render ডাকে
fn admin_layout(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    super::super::render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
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
fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}
fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
}
fn gb_datetime(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}")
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
fn bangla_digits(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_digit() { char::from_u32('০' as u32 + c as u32 - '0' as u32).unwrap() } else { c }).collect()
}
fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}
fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }
fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}
fn slice_utf16(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}
fn iso_time(v: &Value) -> String {
    let Some(ms) = date_ms(Some(v)) else { return String::new() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{sec:02}.{:03}Z", ms.rem_euclid(1000))
}
fn strict_eq(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(x), Some(y)) => x == y,
        _ => false,
    }
}
fn esc_html_q(v: &Value) -> String {
    if v.is_null() { return String::new(); }
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}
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
fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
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
fn status_badge(s: &Value, label: &str) -> String { ui_str("statusBadge", json!([s, label])) }
fn ui_str(op: &str, args: Value) -> String { text(&ui_call(op, args)) }
fn ui_call(op: &str, args: Value) -> Value { crate::admin_ui::call(&json!({"op": op, "args": args})) }
fn us_date(v: Option<&Value>, second: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {d}, {y}, {h12}:{min:02}{} {}", MON[(m - 1) as usize],
        if second { format!(":{sec:02}") } else { String::new() }, if h < 12 { "AM" } else { "PM" })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night_batch1_admin() {
        let out = r("admin-announcements", json!({"error":"bad<x>","created":true,"list":[{"id":1,"type":"banner","message_bn":"hi<x>","target_type":"all","starts_at":"2026-01-02T03:04:05.000Z","expires_at":null,"active":true}]}));
        assert!(out.contains("bad&lt;x&gt;") && out.contains("hi&lt;x&gt;") && out.contains("type-banner") && out.contains("aan_all") && out.contains("৯:০৪:০৫") && out.contains("Disable"), "{out}");
        let out = r("admin-game-provider-setup", json!({"success":["ok<x>"],"error":[],"csrfToken":"c","providers":[{"label":"P<x>","note":"n","problems":["prob"],"callbackUrl":"https://cb","healthUrl":"https://h","fields":[{"key":"api_key","label":"Key","source":"admin","secret":true,"masked":"***123","keyStatus":"ok","suggested":"s","hint":"h","value":"v"},{"key":"mode","label":"Mode","source":"env","options":["a","b"],"value":"b","suggested":"a"}]}]}));
        assert!(out.contains("ok&lt;x&gt;") && out.contains("P&lt;x&gt;") && out.contains("value=\"b\" selected") && out.contains("clear__api_key") && out.contains("data-key-status=\"ok\"") && out.contains("ap5_off"), "{out}");
        let out = r("admin-payment-methods", json!({"methodKeys":["bkash","nagad"],"filterMethod":"bkash","filterStatus":"active","methods":[{"id":2,"method":"bkash","account_number":"01<x>","account_type":"agent","status":"active","updated_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("01&lt;x&gt;") && out.contains("2026-01-02 03:04") && out.contains("badge-blue") && out.contains("selected"), "{out}");
        let out = r("admin-queue-jobs", json!({"jobs":[{"id":1,"type":"mail<x>","payload":{"a":1},"status":"failed","attempts":2,"max_attempts":3,"last_error":"e<x>","created_at":"2026-01-02T03:04:05.000Z"}],"filters":{"status":"failed","type":"mail"},"stats":{"pending":1,"processing":0,"completed":2,"failed":1,"deadLetter":0},"queueStatus":{"enabled":true,"running":true},"health":{"level":"healthy","issues":["i<x>"],"stalledJobs":0,"oldestPendingAgeSec":120,"lastTickAt":"2026-01-02T03:04:05.000Z"},"statsByType":[{"type":"mail","pending":1,"processing":0,"completed":2,"failed":1,"avgDurationMs":50}],"throughput":[{"completed":3,"failed":1}],"types":["mail"],"page":1,"totalPages":2}));
        assert!(out.contains("mail&lt;x&gt;") && out.contains("Jan 2, 2026") && out.contains("/admin/queue-jobs/1/retry") && out.contains("{&quot;a&quot;:1}") && out.contains("i&lt;x&gt;"), "{out}");
        for p in ["admin/announcements", "admin/gameProviderSetup", "admin/payment-methods", "admin/queue-jobs"] {
            assert!(super::super::super::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}

}

pub(crate) mod night2 {
//! night-batch-2 admin পেজ — native Rust rendering (partials.rs থেকে সরানো, helper এখানে duplicate)।
use serde_json::{json, Value};
use std::path::Path;

fn nb_loc_or0(v: Option<&Value>, en: bool) -> String {
    match v { Some(x) if truthy(x) => locale_num(Some(x), en), _ => locale_num(Some(&json!(0)), en) }
}

/// night-batch-2 পেজের ছোট হিসাব
fn nb_obj(pairs: Vec<(&str, Option<Value>)>) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in pairs { if let Some(v) = v { m.insert(k.into(), v); } }
    Value::Object(m)
}

/// admin/games qstr(o)
fn nb_games_qstr(cat: &str, prov: &str, badge: &str, status: &str, q: &str, over: &Value) -> String {
    let mut o: Vec<(&str, Value)> = vec![("category", json!(cat)), ("provider", json!(prov)),
        ("badge", json!(badge)), ("status", json!(status)), ("q", json!(q))];
    if let Some(m) = over.as_object() {
        for (k, v) in m {
            if let Some(slot) = o.iter_mut().find(|(key, _)| *key == k.as_str()) { slot.1 = v.clone(); }
            else { o.push((Box::leak(k.clone().into_boxed_str()), v.clone())); }
        }
    }
    o.iter().map(|(k, v)| format!("{k}={}", encode_uri(&or(v, "")))).collect::<Vec<_>>().join("&")
}

fn nb_game_rows(games: &[Value], t: &dyn Fn(&str) -> String) -> String {
    if games.is_empty() {
        return format!("<tr><td colspan=\"8\" class=\"text-center is-center is-muted\">{}</td></tr>", t("adg_no_games"));
    }
    let l_edit = esc_html_q(&json!(t("admin_ui_edit")));
    let l_delete = esc_html_q(&json!(t("admin_ui_delete")));
    let mut out = String::new();
    for g in games {
        let id = string_of(g.get("id"));
        let bc = match get(g, "badge").as_str() {
            Some("hot") => "u-bg-danger-soft u-danger", Some("pop") => "u-bg-warning-soft u-warning",
            Some("new") => "u-bg-brand-soft u-brand", _ => "u-bg-elevated u-text-2" };
        let thumb = if truthy(get(g, "thumbnail_url")) {
            format!("<img src=\"{}\" alt=\"\" data-thumb-img=\"{id}\" loading=\"lazy\" class=\"adg-thumb\">", esc_html_q(get(g, "thumbnail_url")))
        } else {
            format!("<span class=\"text-xl\" data-thumb-img=\"{id}\">{}</span>", esc_html_q(&json!(or(get(g, "emoji"), "🎮"))))
        };
        let badge = if truthy(get(g, "badge")) {
            format!("<span class=\"px-2.5 py-1 text-xs font-bold rounded-full {bc}\">{}</span>", esc_html_q(get(g, "badge")))
        } else { "<span class=\"u-text-2\">-</span>".into() };
        out += &format!("<tr class=\"\"><td class=\"\"><input type=\"checkbox\" name=\"ids\" value=\"{id}\" class=\"row-check\"></td><td class=\"\"><div class=\"flex items-center gap-2\">{thumb}</div></td><td class=\"\"><p class=\"font-medium u-text-1\">{}</p><p class=\"text-xs u-text-2\">{}</p></td><td class=\"is-muted\">{}</td><td class=\"is-muted\">{}</td><td class=\"\">{badge}</td><td class=\"\"><form method=\"POST\" action=\"/admin/games/{id}/toggle\"><label class=\"relative inline-flex items-center cursor-pointer\"><input type=\"checkbox\" data-auto-submit {} class=\"sr-only peer\"><div class=\"w-9 h-5 u-bg-elevated u-bg-success-soft rounded-full peer peer-checked:after:translate-x-4 after:content-[''] after:absolute after:top-0.5 after:left-0.5 u-bg-card after:rounded-full after:h-4 after:w-4 after:transition-all u-success\"></div></label></form></td><td class=\"\"><div class=\"flex items-center justify-center gap-1.5\"><button type=\"button\" data-edit-game=\"{id}\" aria-label=\"{l_edit}\" title=\"{l_edit}\" class=\"ui-btn ui-btn--secondary ui-btn--sm\"><i class=\"fas fa-pen\"></i></button><form method=\"POST\" action=\"/admin/games/{id}/delete\" data-confirm=\"{}\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\" aria-label=\"{l_delete}\" title=\"{l_delete}\"><i class=\"fas fa-trash\"></i></button></form></div></td></tr>",
            esc_html_q(get(g, "name")), esc_html_q(get(g, "slug")), esc_html_q(get(g, "category")),
            esc_html_q(&json!(or(get(g, "provider"), "-"))),
            if truthy(get(g, "is_active")) { "checked" } else { "" }, t("adg_delete_confirm"));
    }
    out
}

fn nb_or_val(s: &Value, k: &str, default: Value) -> Value {
    if truthy(get(s, k)) { get(s, k).clone() } else { default }
}

fn nb_present_val(s: &Value, k: &str, default: Value) -> Value {
    match s.get(k) { Some(v) if !v.is_null() && v.as_str() != Some("") => v.clone(), _ => default }
}

fn nb_field(name: &str, label: String, typ: &str, value: Value, step: Option<&str>, extra: Option<&str>) -> String {
    format!("<div><label class=\"block text-sm font-medium mb-1.5 u-text-1\">{label}</label><input type=\"{typ}\" name=\"{name}\" value=\"{}\"{}{} class=\"ui-input w-full\"></div>",
        esc_html_q(&value),
        step.map(|x| format!(" step=\"{x}\"")).unwrap_or_default(),
        extra.map(|x| format!(" {x}")).unwrap_or_default())
}

fn nb_enforcement_rows(l: &Value, s: &Value, t: &dyn Fn(&str) -> String) -> String {
    let rules = get(get(l, "numberRules"), "SETTING_RULES").clone();
    let defs = get(get(l, "numberRules"), "SETTING_DEFAULTS").clone();
    let money_value = |key: &str, fallback: Option<Value>| -> f64 {
        let raw = s.get(key);
        if let Some(v) = raw.filter(|v| v.is_string() || v.is_number()) {
            let rule = get(&rules, key);
            let parsed = livo_core::money::parse_number(&json!({"raw": text(v),
                "min": if rule.get("min").is_some() { get(rule, "min").clone() } else { json!(0) },
                "max": get(rule, "max"), "decimals": if rule.get("decimals").is_some() { get(rule, "decimals").clone() } else { json!(0) }}));
            if parsed.is_number() { return js_num(Some(&parsed)); }
        }
        fallback.map_or(f64::NAN, |v| js_num(Some(&v)))
    };
    let commission_on = get(s, "commission_enforcement_enabled").as_str() == Some("true");
    let max_daily = money_value("max_daily_bets", Some(json!(0)));
    let dep_comm = money_value("deposit_commission_percent", Some(json!(0)));
    let wd_comm = money_value("withdraw_commission_percent", Some(json!(0)));
    let rows: [(&str, String, f64, bool); 5] = [
        ("min_deposit", t("adms_min_deposit"), money_value("min_deposit", defs.get("min_deposit").cloned()), true),
        ("min_withdraw", t("adms_min_withdraw"), money_value("min_withdraw", defs.get("min_withdraw").cloned()), true),
        ("max_daily_bets", t("adms_max_daily_bets"), max_daily, max_daily > 0.0),
        ("deposit_commission_percent", t("adms_dep_commission"), dep_comm, commission_on && dep_comm > 0.0),
        ("withdraw_commission_percent", t("adms_wd_commission"), wd_comm, commission_on && wd_comm > 0.0),
    ];
    rows.iter().map(|(key, label, value, on)| format!(
        "<tr data-enforce=\"{key}\" data-on=\"{}\"><td>{}</td><td>{}</td><td>{}</td></tr>",
        if *on { "1" } else { "0" }, esc_html_q(&json!(label)), esc_html_q(&json!(num_str(*value))),
        if *on { format!("✅ {}", t("adms_enf_on")) } else { format!("⛔ {}", t("adms_enf_off")) })).collect()
}

fn nb_admin_rows(l: &Value, t: &dyn Fn(&str) -> String) -> String {
    let admins = get(l, "admins").as_array().cloned().unwrap_or_default();
    let current = string_of(get(l, "user").get("id"));
    let mut out = String::new();
    for a in &admins {
        let action = if string_of(a.get("id")) == current {
            format!("<span class=\"text-xs u-text-2\">{}</span>", t("adms_you"))
        } else {
            format!("<form method=\"POST\" action=\"/admin/settings/admins/{}/demote\" data-confirm=\"{}\" class=\"flex gap-1 justify-center\"><input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"{}\" aria-label=\"2FA\" class=\"ui-input w-20 font-mono\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form>",
                string_of(a.get("id")), t("adms_demote_confirm"), t("ap5_2fa"), t("ap5_remove_admin"))
        };
        out += &format!("<tr class=\"\"><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"is-muted\">{}</td><td class=\"text-center is-center\">{action}</td></tr>",
            esc_html_q(get(a, "username")), esc_html_q(&json!(or(get(a, "email"), "-"))),
            locale_day(a.get("created_at"), true));
    }
    if out.is_empty() {
        format!("<tr><td colspan=\"4\" class=\"text-center is-center is-muted\">{}</td></tr>", t("adms_no_admins"))
    } else { out }
}

fn truthy(v: &Value) -> bool {
    match v { Value::Null => false, Value::Bool(b) => *b, Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0), Value::String(s) => !s.is_empty(), _ => true }
}

/// EJS <%= %> escape (ejs-utils escapeXML)
fn esc(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&#34;").replace('\'', "&#39;")
}

fn get<'a>(l: &'a Value, k: &str) -> &'a Value { l.get(k).unwrap_or(&Value::Null) }

fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }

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

/// sms-health hWhen: en-GB, Asia/Dhaka, দিন-মাস-ঘণ্টা-মিনিট
/// en-GB তারিখ (দিন/মাস/বছর, দুই অঙ্ক)
fn gb_day(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, ..) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}")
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

/// JS String(v); ঘর না থাকলে "undefined", null হলে "null"
fn string_of(v: Option<&Value>) -> String {
    match v { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(x) => text(x) }
}

/// admin-layout include
fn admin_layout(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    crate::partials::render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}

/// legacy-admins-এর নিজের esc(): " → &quot;, একক উদ্ধৃতি ছোঁয় না
/// escapeHtml (news-detail/role-edit): " → &quot;, ' → &#39;, null হলে খালি
fn esc_html_q(v: &Value) -> String {
    if v.is_null() { return String::new(); }
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}

fn text(v: &Value) -> String {
    match v { Value::Null => String::new(), Value::String(s) => s.clone(), Value::Bool(b) => b.to_string(),
        Value::Number(n) => { let f = n.as_f64().unwrap_or(0.0); if f == f.trunc() && f.abs() < 1e15 { format!("{}", f as i64) } else { n.to_string() } }
        Value::Array(a) => a.iter().map(|x| if x.is_null() { String::new() } else { text(x) }).collect::<Vec<_>>().join(","),
        _ => "[object Object]".into() }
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

/// intl.js new Date(v).toLocaleString('en-US'|'bn-BD') (UTC); v JSON-এ ISO লেখা হয়ে আসে
fn locale_date(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    let date = if en { format!("{m}/{d}/{y}") } else { format!("{d}/{m}/{y}") };
    let out = format!("{date}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" });
    if en { out } else { bangla_digits(&out) }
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

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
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
        "admin-referrals" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let summary = get(&l, "summary").clone();
            let summary = &summary;
            let referrals = get(&l, "referrals").as_array().cloned().unwrap_or_default();
            let page_n = js_num(l.get("page"));
            let pages_n = js_num(l.get("totalPages"));
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "referrals", "part": "open", "title": t("admin_title_referrals"), "active": "referrals", "pageHeader": {"phTitle": t("arf_page_title"), "phSubtitle": t("arf_page_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div class=\"u-grid u-grid--kpi dz27-1\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_referrals"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(get(summary, "totalReferrals")));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_bonus_paid"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz27-2\">";
            out += &(esc(get(summary, "bonusPaidCount")));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_pending"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz27-3\">";
            out += &(esc(&json!(num_str(js_num(summary.get("totalReferrals")) - js_num(summary.get("bonusPaidCount")) - if truthy(get(summary, "heldCount")) { js_num(summary.get("heldCount")) } else { 0.0 }))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_held"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(or(get(summary, "heldCount"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_commission_paid"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">৳ ";
            out += &(esc(&json!(locale_num(summary.get("totalCommissionPaid"), true))));
            out += "</div></div>\n      </div>\n\n      <div class=\"ui-card dz27-4\">\n        <form class=\"dz27-5\" method=\"GET\" action=\"/admin/referrals\">\n          <input class=\"ui-input dz27-6\" type=\"text\" name=\"search\" value=\"";
            out += &(esc(&json!(or(get(&l, "search"), ""))));
            out += "\" placeholder=\"";
            out += &(te("admin_ph_search_referrer"));
            out += "\">\n          <select class=\"ui-select dz27-7\" name=\"status\">\n            <option value=\"\">";
            out += &(te("admin_filter_all_status"));
            out += "</option>\n            <option value=\"bonus_paid\" ";
            out += &(if get(&l, "status").as_str() == Some("bonus_paid") { "selected".to_string() } else { String::new() });
            out += ">";
            out += &(te("admin_stat_bonus_paid"));
            out += "</option>\n            <option value=\"pending\" ";
            out += &(if get(&l, "status").as_str() == Some("pending") { "selected".to_string() } else { String::new() });
            out += ">";
            out += &(te("admin_status_pending"));
            out += "</option>\n          </select>\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-search\"></i> ";
            out += &(te("admin_btn_search"));
            out += "</button>\n          ";
            if truthy(get(&l, "search")) || truthy(get(&l, "status")) {
            out += "\n            <a class=\"ui-btn\" href=\"/admin/referrals\">";
            out += &(te("admin_btn_reset"));
            out += "</a>\n          ";
            }
            out += "\n        </form>\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(esc(&json!(js_replace(&t("arf_all_referrals"), "{n}", &string_of(l.get("total"))))));
            out += "</div>\n        <div class=\"dz27-8\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr>\n                <th>";
            out += &(te("admin_col_referrer"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_referred_user"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_status"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_total_commission"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_referral_date"));
            out += "</th>\n                <th class=\"dz27-9\">";
            out += &(te("admin_col_action"));
            out += "</th>\n              </tr>\n            </thead>\n            <tbody>\n              ";
            if !referrals.is_empty() {
            out += "\n                ";
            for r in &referrals {
            out += "\n                  <tr>\n                    <td>\n                      <div class=\"dz27-10\">@";
            out += &(esc(get(r, "referrer_username")));
            out += "</div>\n                      <div class=\"dz27-11\">";
            out += &(te("arf_code"));
            out += " ";
            out += &(esc(&json!(or(get(r, "referrer_code"), "-"))));
            out += "</div>\n                    </td>\n                    <td>\n                      <div class=\"dz27-10\">@";
            out += &(esc(get(r, "referred_username")));
            out += "</div>\n                      <div class=\"dz27-11\">";
            out += &(te("arf_joined"));
            out += " ";
            out += &(esc(&json!(if truthy(get(r, "referred_joined_at")) { locale_day(r.get("referred_joined_at"), en) } else { "—".into() })));
            out += "</div>\n                    </td>\n                    <td>\n                      ";
            if truthy(get(r, "signup_bonus_paid")) {
            out += "\n                        <span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_stat_bonus_paid"));
            out += "</span>\n                      ";
            } else {
            out += "\n                        <span class=\"ui-badge ui-badge--warning\">";
            out += &(te("admin_status_pending"));
            out += "</span>\n                      ";
            }
            out += "\n                      <div class=\"dz27-12\">\n                        ";
            out += &(esc(&json!(if truthy(get(r, "first_deposit_done")) { t("arf_dep_done") } else { t("arf_dep_pending") })));
            out += "\n                      </div>\n                    </td>\n                    <td class=\"dz27-10\">৳ ";
            out += &(esc(&json!(nb_loc_or0(r.get("commission_earned"), true))));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(if truthy(get(r, "created_at")) { if en { gb_day(r.get("created_at")) } else { locale_day(r.get("created_at"), false) } } else { "—".into() })));
            out += "</td>\n                    <td class=\"dz27-13\">\n                      ";
            if get(r, "reward_status").as_str() == Some("pending_review") && truthy(get(r, "reward_id")) {
            out += "\n                        <form method=\"POST\" action=\"/admin/referrals/";
            out += &(esc(get(r, "reward_id")));
            out += "/approve\" class=\"u-inline\">\n                          <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n                          <button type=\"submit\" class=\"ui-btn ui-btn--sm ui-btn--primary\">";
            out += &(te("admin_btn_approve"));
            out += "</button>\n                        </form>\n                        <form method=\"POST\" action=\"/admin/referrals/";
            out += &(esc(get(r, "reward_id")));
            out += "/reject\" class=\"u-inline\">\n                          <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l, "csrfToken"), ""))));
            out += "\">\n                          <input class=\"ui-input\" type=\"text\" name=\"reason\" required maxlength=\"500\" placeholder=\"";
            out += &(te("arf_review_reason_ph"));
            out += "\">\n                          <button type=\"submit\" class=\"ui-btn ui-btn--sm\">";
            out += &(te("admin_btn_reject"));
            out += "</button>\n                        </form>\n                      ";
            }
            out += "\n                      <a class=\"ui-btn ui-btn--sm\" href=\"/admin/users/";
            out += &(esc(get(r, "referrer_id")));
            out += "\">";
            out += &(te("admin_col_referrer"));
            out += "</a>\n                      <a class=\"ui-btn ui-btn--sm\" href=\"/admin/users/";
            out += &(esc(get(r, "referred_id")));
            out += "\">";
            out += &(te("admin_label_referred"));
            out += "</a>\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"6\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_referrals"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n      <div class=\"dz27-14\">\n        ";
            if page_n > 1.0 {
            out += "\n          <a class=\"ui-btn\" href=\"/admin/referrals?page=";
            out += &(esc(&json!(num_str(page_n - 1.0))));
            out += "&search=";
            out += &(esc(&json!(encode_uri(&or(get(&l, "search"), "")))));
            out += "&status=";
            out += &(esc(&json!(or(get(&l, "status"), ""))));
            out += "\">&larr; ";
            out += &(te("admin_pagination_prev"));
            out += "</a>\n        ";
            }
            out += "\n        <span class=\"dz27-15\">";
            out += &(esc(&json!(js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))))));
            out += "</span>\n        ";
            if page_n < pages_n {
            out += "\n          <a class=\"ui-btn\" href=\"/admin/referrals?page=";
            out += &(esc(&json!(num_str(page_n + 1.0))));
            out += "&search=";
            out += &(esc(&json!(encode_uri(&or(get(&l, "search"), "")))));
            out += "&status=";
            out += &(esc(&json!(or(get(&l, "status"), ""))));
            out += "\">";
            out += &(te("admin_pagination_next"));
            out += " &rarr;</a>\n        ";
            }
            out += "\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-games" => {
            let f_cat = or(get(&l, "selectedCategory"), "all");
            let f_prov = or(get(&l, "selectedProvider"), "all");
            let f_badge = or(get(&l, "selectedBadge"), "all");
            let f_status = or(get(&l, "selectedStatus"), "all");
            let search_q = or(get(&l, "searchQ"), "");
            let games = get(&l, "games").as_array().cloned().unwrap_or_default();
            let page_n = js_num(l.get("page"));
            let pages_n = js_num(l.get("totalPages"));
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n\n  ";
                for msg in get(&l, "success").as_array().cloned().unwrap_or_default() { out += &format!("<div class=\"ui-alert ui-alert--success mb-4\">{}</div>", esc_html_q(&msg)); }
                out += "\n  ";
                for msg in get(&l, "error").as_array().cloned().unwrap_or_default() { out += &format!("<div class=\"ui-alert ui-alert--danger mb-4\">{}</div>", esc_html_q(&msg)); }
                out += "\n\n  <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n    <div>\n      <p class=\"u-text-2 text-sm mt-0.5\">";
                out += &(js_replace(&js_replace(&js_replace(&t("adg_summary"), "{total}", &string_of(l.get("totalGames"))), "{active}", &string_of(l.get("activeGames"))), "{inactive}", &num_str(js_num(l.get("totalGames")) - js_num(l.get("activeGames")))));
                out += "</p>\n    </div>\n    <button data-modal-open=\"addModal\" aria-label=\"";
                out += &(t("adg_add_game"));
                out += "\" title=\"";
                out += &(t("adg_add_game"));
                out += "\"\n      class=\"ui-btn ui-btn--primary gap-2\">\n      <i class=\"fas fa-plus\"></i> ";
                out += &(t("adg_add_game"));
                out += "\n    </button>\n  </div>\n\n  <div class=\"grid grid-cols-2 md:grid-cols-4 gap-4 mb-6\">\n    ";
                for (label, val, cls) in [(t("adg_total_games"), string_of(l.get("totalGames")), "u-text-1"), (t("adg_active"), string_of(l.get("activeGames")), "u-success"), (t("adg_inactive"), num_str(js_num(l.get("totalGames")) - js_num(l.get("activeGames"))), "u-danger"), (t("adg_this_page"), games.len().to_string(), "u-brand")] { out += &format!("<div class=\"ui-card p-4 text-center\"><p class=\"text-xs u-text-2 mb-1\">{label}</p><p class=\"ui-kpi__value ui-kpi__value--sm {cls}\">{val}</p></div>"); }
                out += "\n  </div>\n\n  <div class=\"flex gap-2 overflow-x-auto pb-1 mb-4\">\n    ";
                for (c, label) in [("all", t("adg_all")), ("hot", "🔥 Hot".into()), ("slots", "🎰 Slots".into()), ("live", "📹 Live".into()), ("sports", "⚽ Sports".into()), ("poker", "♠️ Poker".into()), ("casino", "🎲 Casino".into()), ("fishing", "🎣 Fishing".into()), ("table", "🃏 Table".into())] { out += &format!("<a href=\"/admin/games?{}\" class=\"ui-btn ui-btn--secondary flex-shrink-0 {}\">{label}</a>", nb_games_qstr(&f_cat, &f_prov, &f_badge, &f_status, &search_q, &json!({"category": c, "page": 1})), if f_cat == c { "u-bg-brand-grad u-on-brand u-border-brand" } else { "u-bg-card u-border u-text-2 u-hover-bg" }); }
                out += "\n  </div>\n\n  <form method=\"GET\" action=\"/admin/games\" class=\"flex flex-wrap gap-3 mb-5\">\n    <input type=\"hidden\" name=\"category\" value=\"";
                out += &(esc_html_q(&json!(f_cat.clone())));
                out += "\">\n    <input type=\"text\" name=\"q\" value=\"";
                out += &(esc_html_q(&json!(search_q.clone())));
                out += "\" placeholder=\"";
                out += &(t("adg_search_placeholder"));
                out += "\"\n      class=\"ui-input flex-1 min-w-40\">\n    <select name=\"status\" class=\"ui-select\">\n      <option value=\"all\" ";
                out += &(if f_status == "all" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("adg_all_status"));
                out += "</option>\n      <option value=\"active\" ";
                out += &(if f_status == "active" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("adg_active"));
                out += "</option>\n      <option value=\"inactive\" ";
                out += &(if f_status == "inactive" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("adg_inactive"));
                out += "</option>\n    </select>\n    <select name=\"badge\" class=\"ui-select\">\n      <option value=\"all\" ";
                out += &(if f_badge == "all" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("adg_all_badges"));
                out += "</option>\n      <option value=\"hot\" ";
                out += &(if f_badge == "hot" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("ap5_hot"));
                out += "</option>\n      <option value=\"pop\" ";
                out += &(if f_badge == "pop" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("ap5_popular"));
                out += "</option>\n      <option value=\"new\" ";
                out += &(if f_badge == "new" { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("ap5_new"));
                out += "</option>\n    </select>\n    <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("adg_filter"));
                out += "</button>\n    <a href=\"/admin/games\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("adg_reset"));
                out += "</a>\n  </form>\n\n  <form method=\"POST\" action=\"/admin/games/bulk-toggle\" id=\"bulkForm\">\n    <input type=\"hidden\" name=\"action\" id=\"bulkAction\" value=\"\">\n    <div class=\"ui-card overflow-x-auto mb-4\">\n      <div class=\"flex items-center justify-between px-5 py-3 border-b u-border u-bg-subtle\">\n        <span class=\"text-sm u-text-2\">";
                out += &(js_replace(&js_replace(&js_replace(&t("adg_results"), "{total}", &format!("<strong>{}</strong>", string_of(l.get("total")))), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))));
                out += "</span>\n        <div class=\"flex gap-2\">\n          <button type=\"button\" data-bulk-action=\"activate\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">✅ ";
                out += &(t("adg_active"));
                out += "</button>\n          <button type=\"button\" data-bulk-action=\"deactivate\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">❌ ";
                out += &(t("adg_inactive"));
                out += "</button>\n        </div>\n      </div>\n      <table class=\"ui-table ui-table--cards\">\n        <thead><tr class=\"text-left\">\n          <th class=\"\"><input type=\"checkbox\" id=\"selectAll\" data-toggle-all></th>\n          <th class=\"is-muted\">";
                out += &(t("adg_col_icon"));
                out += "</th>\n          <th class=\"is-muted\">";
                out += &(t("adg_col_name"));
                out += "</th>\n          <th class=\"is-muted\">";
                out += &(t("adg_col_category"));
                out += "</th>\n          <th class=\"is-muted\">";
                out += &(t("adg_col_provider"));
                out += "</th>\n          <th class=\"is-muted\">";
                out += &(t("adg_col_badge"));
                out += "</th>\n          <th class=\"is-muted\">";
                out += &(t("adg_col_status"));
                out += "</th>\n          <th class=\"text-center is-center is-muted\">";
                out += &(t("adg_col_action"));
                out += "</th>\n        </tr></thead>\n        <tbody class=\"divide-y u-divide\">\n          ";
                out += &(nb_game_rows(&games, &t));
                out += "\n        </tbody>\n      </table>\n    </div>\n  </form>\n\n  <div class=\"flex justify-center gap-3 items-center\">\n    ";
                if page_n > 1.0 { out += &format!("<a href=\"/admin/games?{}\" class=\"ui-btn ui-btn--secondary\">← {}</a>", nb_games_qstr(&f_cat, &f_prov, &f_badge, &f_status, &search_q, &json!({"page": num_str(page_n - 1.0)})), t("adg_prev")); }
                out += "\n    <span class=\"text-sm u-text-2\">";
                out += &(js_replace(&js_replace(&t("adg_page_x_of_y"), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))));
                out += "</span>\n    ";
                if page_n < pages_n { out += &format!("<a href=\"/admin/games?{}\" class=\"ui-btn ui-btn--secondary\">{} →</a>", nb_games_qstr(&f_cat, &f_prov, &f_badge, &f_status, &search_q, &json!({"page": num_str(page_n + 1.0)})), t("adg_next")); }
                out += "\n  </div>\n</div>\n\n<!-- Add Modal -->\n<div id=\"addModal\" class=\"ui-modal-overlay\" data-ui-modal hidden>\n  <div class=\"ui-modal\" role=\"dialog\" aria-modal=\"true\">\n    <div class=\"flex items-center justify-between px-6 py-4 border-b u-border\">\n      <h3 class=\"font-semibold u-text-1\">";
                out += &(t("adg_add_heading"));
                out += "</h3>\n      <button data-modal-close=\"addModal\" aria-label=\"";
                out += &(t("adg_close"));
                out += "\" class=\"u-text-2\"><i class=\"fas fa-times\"></i></button>\n    </div>\n    <form method=\"POST\" action=\"/admin/games/add\" class=\"p-6 space-y-4\">\n      <div class=\"grid grid-cols-2 gap-4\">\n        <div class=\"col-span-2\"><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_game_name"));
                out += "</label><input name=\"name\" required class=\"ui-input w-full\"></div>\n        <div class=\"col-span-2\"><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_slug_auto"));
                out += "</label><input name=\"slug\" class=\"ui-input w-full\" placeholder=\"provider-slug:game-id\"></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_emoji"));
                out += "</label><input name=\"emoji\" value=\"🎮\" class=\"ui-input w-full\"></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_badge"));
                out += "</label><select name=\"badge\" class=\"ui-select w-full\"><option value=\"\">";
                out += &(t("adm_none"));
                out += "</option><option value=\"hot\">";
                out += &(t("ap5_hot"));
                out += "</option><option value=\"pop\">";
                out += &(t("ap5_popular"));
                out += "</option><option value=\"new\">";
                out += &(t("ap5_new"));
                out += "</option></select></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_category_req"));
                out += "</label><select name=\"category\" required class=\"ui-select w-full\"><option value=\"slots\">";
                out += &(t("ap5_slots"));
                out += "</option><option value=\"live\">";
                out += &(t("ap5_live"));
                out += "</option><option value=\"sports\">";
                out += &(t("ap5_sports"));
                out += "</option><option value=\"poker\">";
                out += &(t("ap5_poker"));
                out += "</option><option value=\"casino\">";
                out += &(t("ap5_casino"));
                out += "</option><option value=\"fishing\">";
                out += &(t("ap5_fishing"));
                out += "</option><option value=\"table\">";
                out += &(t("ap5_table"));
                out += "</option></select></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_provider_req"));
                out += "</label><input name=\"provider\" required class=\"ui-input w-full\" placeholder=\"Jili\"></div>\n      </div>\n      <div class=\"flex gap-3 justify-end pt-2\">\n        <button type=\"button\" data-modal-close=\"addModal\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("adg_cancel"));
                out += "</button>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("adg_add"));
                out += "</button>\n      </div>\n    </form>\n  </div>\n</div>\n\n<!-- Edit Modal -->\n<div id=\"editModal\" class=\"ui-modal-overlay\" data-ui-modal hidden>\n  <div class=\"ui-modal\" role=\"dialog\" aria-modal=\"true\">\n    <div class=\"flex items-center justify-between px-6 py-4 border-b u-border\">\n      <h3 class=\"font-semibold u-text-1\" id=\"editTitle\">";
                out += &(t("adg_edit_heading"));
                out += "</h3>\n      <button data-modal-close=\"editModal\" aria-label=\"";
                out += &(t("adg_close"));
                out += "\" class=\"u-text-2\"><i class=\"fas fa-times\"></i></button>\n    </div>\n    <form method=\"POST\" id=\"editForm\" action=\"#\" class=\"p-6 space-y-4\">\n      <div class=\"grid grid-cols-2 gap-4\">\n        <div class=\"col-span-2\"><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_game_name"));
                out += "</label><input id=\"e_name\" name=\"name\" required class=\"ui-input w-full\"></div>\n        <div class=\"col-span-2\"><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_slug"));
                out += "</label><input id=\"e_slug\" name=\"slug\" class=\"ui-input w-full\"></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_emoji"));
                out += "</label><input id=\"e_emoji\" name=\"emoji\" class=\"ui-input w-full\"></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_badge"));
                out += "</label><select id=\"e_badge\" name=\"badge\" class=\"ui-select w-full\"><option value=\"\">";
                out += &(t("adm_none"));
                out += "</option><option value=\"hot\">";
                out += &(t("ap5_hot"));
                out += "</option><option value=\"pop\">";
                out += &(t("ap5_popular"));
                out += "</option><option value=\"new\">";
                out += &(t("ap5_new"));
                out += "</option></select></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_category_req"));
                out += "</label><select id=\"e_category\" name=\"category\" required class=\"ui-select w-full\"><option value=\"slots\">";
                out += &(t("ap5_slots"));
                out += "</option><option value=\"live\">";
                out += &(t("ap5_live"));
                out += "</option><option value=\"sports\">";
                out += &(t("ap5_sports"));
                out += "</option><option value=\"poker\">";
                out += &(t("ap5_poker"));
                out += "</option><option value=\"casino\">";
                out += &(t("ap5_casino"));
                out += "</option><option value=\"fishing\">";
                out += &(t("ap5_fishing"));
                out += "</option><option value=\"table\">";
                out += &(t("ap5_table"));
                out += "</option></select></div>\n        <div><label class=\"block text-xs font-semibold u-text-2 mb-1\">";
                out += &(t("adg_provider_req"));
                out += "</label><input id=\"e_provider\" name=\"provider\" required class=\"ui-input w-full\"></div>\n      </div>\n      <div class=\"flex gap-3 justify-end pt-2\">\n        <button type=\"button\" data-modal-close=\"editModal\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("adg_cancel"));
                out += "</button>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("adg_save"));
                out += "</button>\n      </div>\n    </form>\n  </div>\n</div>\n\n<script type=\"application/json\" id=\"gamesData\">";
                out += &(json_safe(Value::Array(games.iter().map(|g| nb_obj(vec![("id", g.get("id").cloned()), ("name", g.get("name").cloned()), ("slug", g.get("slug").cloned()), ("emoji", Some(if truthy(get(g, "emoji")) { get(g, "emoji").clone() } else { json!("🎮") })), ("category", g.get("category").cloned()), ("provider", Some(json!(or(get(g, "provider"), "")))), ("badge", Some(json!(or(get(g, "badge"), ""))))])).collect())));
                out += "</script>\n<script src=\"/js/admin-games.js\"></script>\n\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "games", "title": t("ap5_games_management"), "active": "games", "body": body}));
            format!("\n{out}\n")
        }
        "admin-notification-template-form" => {
            let tpl = if truthy(get(&l, "tmpl")) { get(&l, "tmpl").clone() } else { json!({}) };
            let tpl = &tpl;
            let is_edit = truthy(get(tpl, "id"));
            let action = if is_edit { format!("/admin/notification-templates/{}", string_of(tpl.get("id"))) } else { "/admin/notification-templates".to_string() };
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-4xl mx-auto space-y-5\">\n    <div class=\"flex items-center gap-3\">\n        <a href=\"/admin/notification-templates\" class=\"u-text-2\"><i class=\"fas fa-arrow-left\"></i></a>\n        <h1 class=\"text-2xl font-semibold u-text-1\">";
                out += &(if is_edit { t("ntf_edit_heading") } else { t("ntf_new_heading") });
                out += "</h1>\n    </div>\n\n    ";
                if truthy(get(&l, "error")) { out += &format!("<div class=\"px-4 py-3 u-bg-danger-soft u-danger u-r-card text-sm font-medium\">❌ {}</div>", esc_html_q(get(&l, "error"))); }
                out += "\n\n    <form method=\"POST\" action=\"";
                out += &(action.clone());
                out += "\" id=\"tmplForm\" class=\"ui-card p-6 space-y-4\">\n        <div class=\"grid grid-cols-1 sm:grid-cols-3 gap-4\">\n            <div>\n                <label class=\"block text-xs font-semibold u-text-2 mb-1.5\">";
                out += &(t("ap5_template_key"));
                out += " ";
                out += &(if is_edit { t("ntf_immutable") } else { String::new() });
                out += "</label>\n                <input type=\"text\" name=\"template_key\" value=\"";
                out += &(esc_html_q(get(tpl, "template_key")));
                out += "\" placeholder=\"";
                out += &(t("ap5_e_g_otp_verification"));
                out += "\" pattern=\"[a-zA-Z0-9_]{2,80}\" required ";
                out += &(if is_edit { "readonly class=\"ui-input w-full\"".to_string() } else { "class=\"w-full border u-border px-4 py-2.5 u-r-card text-sm\"".to_string() });
                out += ">\n            </div>\n            <div>\n                <label class=\"block text-xs font-semibold u-text-2 mb-1.5\">";
                out += &(t("ntf_channel"));
                out += " ";
                out += &(if is_edit { t("ntf_immutable") } else { String::new() });
                out += "</label>\n                ";
                if is_edit { out += &format!("<input type=\"text\" value=\"{}\" readonly class=\"ui-input w-full capitalize\">", esc_html_q(get(tpl, "channel"))); } else { out += &format!("<select name=\"channel\" id=\"channelSelect\" required class=\"ui-select w-full\"><option value=\"email\">{}</option><option value=\"sms\">SMS</option><option value=\"in_app\">{}</option></select>", t("ap5_email"), t("ap5_in_app")); }
                out += "\n            </div>\n            <div>\n                <label class=\"block text-xs font-semibold u-text-2 mb-1.5\">";
                out += &(t("ntf_language"));
                out += " ";
                out += &(if is_edit { t("ntf_immutable") } else { String::new() });
                out += "</label>\n                ";
                if is_edit { out += &format!("<input type=\"text\" value=\"{}\" readonly class=\"ui-input w-full\">", esc_html_q(get(tpl, "lang"))); } else { out += &format!("<select name=\"lang\" required class=\"ui-select w-full\"><option value=\"bn\">{}</option><option value=\"en\">{}</option></select>", t("ntf_bengali"), t("ap5_english")); }
                out += "\n            </div>\n        </div>\n\n        <div>\n            <label class=\"block text-xs font-semibold u-text-2 mb-1.5\">";
                out += &(t("ntf_name"));
                out += "</label>\n            <input type=\"text\" name=\"name\" value=\"";
                out += &(esc_html_q(get(tpl, "name")));
                out += "\" placeholder=\"";
                out += &(t("ntf_name_placeholder"));
                out += "\" required class=\"ui-input w-full\">\n        </div>\n\n        <div id=\"subjectField\">\n            <label class=\"block text-xs font-semibold u-text-2 mb-1.5\">";
                out += &(t("ntf_subject"));
                out += "</label>\n            <input type=\"text\" name=\"subject\" value=\"";
                out += &(esc_html_q(get(tpl, "subject")));
                out += "\" placeholder=\"";
                out += &(t("ntf_subject_placeholder"));
                out += "\" class=\"ui-input w-full\">\n        </div>\n\n        <div>\n            <label class=\"block text-xs font-semibold u-text-2 mb-1.5\">";
                out += &(t("ntf_body_label"));
                out += "</label>\n            <textarea name=\"body\" id=\"bodyField\" rows=\"8\" required class=\"ui-textarea w-full font-mono\">";
                out += &(esc_html_q(get(tpl, "body")));
                out += "</textarea>\n            <p class=\"text-xs u-text-2 mt-1\">";
                out += &(t("ntf_body_hint"));
                out += "</p>\n        </div>\n\n        <label class=\"flex items-center gap-2\">\n            <input type=\"checkbox\" name=\"is_active\" ";
                out += &(if get(tpl, "is_active") != &json!(false) { "checked".to_string() } else { String::new() });
                out += " class=\"w-4 h-4\">\n            <span class=\"text-sm u-text-1\">";
                out += &(t("ntf_active"));
                out += "</span>\n        </label>\n\n        <div class=\"flex items-center gap-3 pt-2\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">\n                <i class=\"fas fa-save mr-1\"></i> ";
                out += &(if is_edit { t("ntf_update") } else { t("ntf_create") });
                out += "\n            </button>\n            ";
                if is_edit { out += &format!("<button type=\"button\" id=\"previewBtn\" class=\"ui-btn ui-btn--soft-brand\"><i class=\"fas fa-eye mr-1\"></i> {}</button>", t("ntf_preview")); }
                out += "\n        </div>\n    </form>\n\n    ";
                if is_edit {
                                    out += "\n    <!-- প্রিভিউ প্যানেল -->\n    <div id=\"previewPanel\" class=\"ui-card p-6 hidden\">\n        <h3 class=\"font-semibold u-text-1 mb-3 text-sm\"><i class=\"fas fa-eye u-brand mr-2\"></i>";
                                    out += &(t("ntf_preview_heading"));
                                    out += "</h3>\n        <div id=\"previewSubject\" class=\"text-sm font-semibold u-text-1 mb-2\"></div>\n        <div id=\"previewBody\" class=\"text-sm u-bg-subtle u-r-card p-4 border u-border\"></div>\n    </div>\n\n    <!-- টেস্ট সেন্ড প্যানেল -->\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 mb-3 text-sm\"><i class=\"fas fa-paper-plane u-success mr-2\"></i>";
                                    out += &(t("ntf_test_send"));
                                    out += "</h3>\n        <p class=\"text-xs u-text-2 mb-3\">\n            ";
                                    out += &(match get(tpl, "channel").as_str() { Some("email") => t("ntf_test_email"), Some("sms") => t("ntf_test_phone"), _ => t("ntf_test_userid") });
                                    out += " ";
                                    out += &(t("ntf_test_hint"));
                                    out += "\n        </p>\n        <div class=\"flex flex-wrap gap-3\">\n            <input type=\"text\" id=\"testTarget\" placeholder=\"";
                                    out += &(match get(tpl, "channel").as_str() { Some("email") => "you@example.com".to_string(), Some("sms") => "01700000000".to_string(), _ => "user id".to_string() });
                                    out += "\" class=\"ui-input flex-1 min-w-[220px]\">\n            <button type=\"button\" id=\"testSendBtn\" class=\"ui-btn ui-btn--soft-success\">";
                                    out += &(t("ntf_send_test"));
                                    out += "</button>\n        </div>\n        <div id=\"testResult\" class=\"text-xs mt-3\"></div>\n    </div>\n\n    <script type=\"application/json\" id=\"admin-notification-template-formConfig\">";
                                    out += &(js_json(&json!({"templateId": get(tpl, "id")})).replace('<', "\\u003c"));
                                    out += "</script>\n<script src=\"/js/views/admin-notification-template-form.js\"></script>\n    ";
                                } else {
                                    out += "\n    \n    ";
                                }
                out += "\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "notification-template-form", "title": if is_edit { t("ntf_edit_title") } else { t("ntf_new_title") }, "active": "notification-templates", "body": body}));
            format!("\n{out}\n")
        }
        "admin-settings" => {
            let s = if truthy(get(&l, "settings")) { get(&l, "settings").clone() } else { json!({}) };
            let s = &s;
            let commission_on = get(s, "commission_enforcement_enabled").as_str() == Some("true");
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-4xl mx-auto space-y-6\">\n    <h2 class=\"text-2xl font-semibold u-text-1\">";
                out += &(t("ap5_platform_settings"));
                out += "</h2>\n\n    <form method=\"POST\" action=\"/admin/settings/update\" class=\"ui-card p-6 space-y-5\" data-loading-target=\"settingsSaveBtn\" data-loading-label=\"Saving...\">\n        <h3 class=\"font-semibold u-text-1 border-b pb-3\">";
                out += &(t("adms_general"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5\">\n            ";
                out += &(nb_field("site_name", t("adms_site_name"), "text", nb_or_val(s, "site_name", json!("Bet420 Betting")), None, None));
                out += "\n            ";
                out += &(nb_field("support_email", t("adms_support_email"), "email", nb_or_val(s, "support_email", json!("")), None, None));
                out += "\n        </div>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_bet_limits"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5\">\n            ";
                out += &(nb_field("min_bet", t("adms_min_bet"), "number", nb_or_val(s, "min_bet", json!(10)), None, None));
                out += "\n            ";
                out += &(nb_field("max_bet", t("adms_max_bet"), "number", nb_or_val(s, "max_bet", json!(50000)), None, None));
                out += "\n            ";
                out += &(nb_field("max_win", t("adms_max_win"), "number", nb_or_val(s, "max_win", json!(1000000)), None, None));
                out += "\n            ";
                out += &(nb_field("turnover_no_bonus_multiplier", t("adms_turnover_nobonus_mult"), "number", nb_or_val(s, "turnover_no_bonus_multiplier", json!(2)), Some("0.1"), None));
                out += "\n            ";
                out += &(nb_field("turnover_min_odds", t("adms_turnover_min_odds"), "number", nb_or_val(s, "turnover_min_odds", json!(1.5)), Some("0.01"), None));
                out += "\n            ";
                out += &(nb_field("turnover_expiry_hours", t("adms_turnover_expiry_hours"), "number", nb_or_val(s, "turnover_expiry_hours", json!(0)), Some("1"), None));
                out += "\n            ";
                out += &(nb_field("turnover_cashout_counts", t("adms_turnover_cashout_counts"), "number", nb_or_val(s, "turnover_cashout_counts", json!(0)), Some("1"), None));
                out += "\n            ";
                out += &(nb_field("turnover_reset_balance", t("adms_turnover_reset_balance"), "number", nb_present_val(s, "turnover_reset_balance", json!(10)), Some("1"), None));
                out += "\n            ";
                out += &(nb_field("turnover_reset_quiet_minutes", t("adms_turnover_reset_quiet_minutes"), "number", nb_or_val(s, "turnover_reset_quiet_minutes", json!(5)), Some("1"), None));
                out += "\n            ";
                out += &(nb_field("max_daily_bets", t("adms_max_daily_bets"), "number", nb_or_val(s, "max_daily_bets", json!(0)), None, None));
                out += "\n        </div>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_turnover_section"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5\">\n            <div>\n                ";
                out += &(nb_field("turnover_multiplier", t("adms_turnover_mult"), "number", nb_present_val(s, "turnover_multiplier", json!(5)), Some("0.1"), None));
                out += "\n                <p class=\"text-xs u-text-2 mt-1.5\">";
                out += &(t("adms_turnover_mult_note"));
                out += "</p>\n            </div>\n            <div>\n                ";
                out += &(nb_field("free_bet_turnover_multiplier", t("adms_fb_turnover_mult"), "number", nb_present_val(s, "free_bet_turnover_multiplier", json!(3)), Some("0.1"), None));
                out += "\n                <p class=\"text-xs u-text-2 mt-1.5\">";
                out += &(t("adms_fb_turnover_mult_note"));
                out += "</p>\n            </div>\n        </div>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_payment"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5\">\n            ";
                out += &(nb_field("min_deposit", t("adms_min_deposit"), "number", nb_or_val(s, "min_deposit", json!(100)), None, None));
                out += "\n            ";
                out += &(nb_field("max_deposit", t("adms_max_deposit"), "number", nb_or_val(s, "max_deposit", json!(500000)), None, None));
                out += "\n            ";
                out += &(nb_field("min_withdraw", t("adms_min_withdraw"), "number", nb_or_val(s, "min_withdraw", json!(200)), None, None));
                out += "\n            ";
                out += &(nb_field("deposit_commission_percent", t("adms_dep_commission"), "number", nb_or_val(s, "deposit_commission_percent", json!(0)), Some("0.1"), None));
                out += "\n            ";
                out += &(nb_field("withdraw_commission_percent", t("adms_wd_commission"), "number", nb_or_val(s, "withdraw_commission_percent", json!(0)), Some("0.1"), None));
                out += "\n        </div>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_ref_bet_commission_section"));
                out += "</h3>\n        <div class=\"ui-alert ui-alert--warning\">\n            <label class=\"flex items-center gap-3\">\n                <input type=\"hidden\" name=\"referral_bet_commission_enabled\" value=\"false\">\n                <input type=\"checkbox\" name=\"referral_bet_commission_enabled\" value=\"true\" ";
                out += &(if get(s, "referral_bet_commission_enabled").as_str() == Some("true") { "checked".to_string() } else { String::new() });
                out += " class=\"w-5 h-5\">\n                <span class=\"text-sm font-medium u-text-1\">";
                out += &(t("adms_ref_bet_commission_enabled"));
                out += "</span>\n            </label>\n            <p class=\"text-xs u-warning mt-2\"><i class=\"fas fa-triangle-exclamation\"></i> ";
                out += &(t("adms_ref_bet_commission_warning"));
                out += "</p>\n        </div>\n        <div class=\"grid grid-cols-1 md:grid-cols-3 gap-5\">\n            ";
                out += &(nb_field("referral_commission_tier1_percent", t("adms_ref_tier1_percent"), "number", nb_present_val(s, "referral_commission_tier1_percent", json!(0)), Some("0.01"), Some("min=\"0\" max=\"10\"")));
                out += "\n            ";
                out += &(nb_field("referral_commission_tier2_percent", t("adms_ref_tier2_percent"), "number", nb_present_val(s, "referral_commission_tier2_percent", json!(0)), Some("0.01"), Some("min=\"0\" max=\"10\"")));
                out += "\n            ";
                out += &(nb_field("referral_commission_tier3_percent", t("adms_ref_tier3_percent"), "number", nb_present_val(s, "referral_commission_tier3_percent", json!(0)), Some("0.01"), Some("min=\"0\" max=\"10\"")));
                out += "\n        </div>\n        <p class=\"text-xs u-text-2 -mt-3\">";
                out += &(t("adms_ref_tier_hint"));
                out += "</p>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_ref_losscap_section"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5\">\n            <div>\n                ";
                out += &(nb_field("referral_loss_commission_percent", t("adms_ref_loss_percent"), "number", nb_present_val(s, "referral_loss_commission_percent", json!(0.8)), Some("0.01"), None));
                out += "\n                <p class=\"text-xs u-text-2 mt-1.5\">";
                out += &(t("adms_ref_loss_percent_note"));
                out += "</p>\n            </div>\n            <div>\n                ";
                out += &(nb_field("referral_bonus_cap", t("adms_ref_bonus_cap_label"), "number", nb_present_val(s, "referral_bonus_cap", json!(1000)), Some("1"), None));
                out += "\n                <p class=\"text-xs u-text-2 mt-1.5\">";
                out += &(t("adms_ref_bonus_cap_note"));
                out += "</p>\n            </div>\n        </div>\n        <div id=\"referralSlabTable\">\n            <p class=\"text-sm font-medium u-text-1 mb-2\">";
                out += &(t("adms_ref_slab_table_title"));
                out += "</p>\n            <div class=\"overflow-x-auto\"><table class=\"ui-table ui-table--cards\">\n                <thead><tr class=\"is-muted\"><th class=\"text-left\">#</th><th class=\"text-left\">";
                out += &(t("adms_ref_slab_min"));
                out += "</th><th class=\"text-left\">";
                out += &(t("adms_ref_slab_amount"));
                out += "</th></tr></thead>\n                <tbody>";
                for (i, sl) in get(&l, "referralSlabs").as_array().cloned().unwrap_or_default().iter().enumerate() { out += &format!("<tr class=\"\"><td class=\"\">{}</td><td class=\"\" data-slab-min>{}</td><td class=\"\" data-slab-amount>{}</td></tr>", i + 1, esc_html_q(get(sl, "min")), esc_html_q(get(sl, "amount"))); }
                out += "</tbody>\n            </table></div>\n            <p class=\"text-xs u-text-2 mt-1\">";
                out += &(t("adms_ref_slab_table_note"));
                out += "</p>\n        </div>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_ref_bonus_title"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5\">\n            ";
                out += &(nb_field("referral_min_deposit", t("adms_ref_min_deposit"), "number", nb_or_val(s, "referral_min_deposit", json!(500)), Some("1"), None));
                out += "\n        </div>\n        <div>\n            <label class=\"block text-sm font-medium mb-1.5 u-text-1\">";
                out += &(t("adms_ref_slabs"));
                out += "</label>\n            <textarea name=\"referral_slabs\" rows=\"8\" class=\"ui-textarea w-full font-mono\">";
                out += &(esc_html_q(&json!(or(get(s, "referral_slabs"), ""))));
                out += "</textarea>\n            <p class=\"text-xs u-text-2 mt-1\">";
                out += &(t("adms_ref_slabs_hint"));
                out += "</p>\n        </div>\n\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 pt-2\">";
                out += &(t("adms_security"));
                out += "</h3>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5 items-center\">\n            ";
                out += &(nb_field("max_login_attempts", t("adms_max_login"), "number", nb_or_val(s, "max_login_attempts", json!(5)), None, None));
                out += "\n            <label class=\"flex items-center gap-3 mt-6\">\n                <input type=\"hidden\" name=\"maintenance_mode\" value=\"false\">\n                <input type=\"checkbox\" name=\"maintenance_mode\" value=\"true\" ";
                out += &(if truthy(get(s, "maintenance_mode")) { "checked".to_string() } else { String::new() });
                out += " class=\"w-5 h-5\">\n                <span class=\"text-sm font-medium u-text-1\">🔧 ";
                out += &(t("adms_maintenance"));
                out += "</span>\n            </label>\n        </div>\n\n        <button type=\"submit\" id=\"settingsSaveBtn\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("ap5_save_changes"));
                out += "</button>\n        ";
                if truthy(get(&l, "saved")) { out += &format!("<span class=\"ml-4 u-success text-sm font-medium\"><i class=\"fas fa-check-circle\"></i> {}</span>", t("adms_saved")); }
                out += "\n        ";
                if truthy(get(&l, "saveError")) { out += &format!("<span class=\"ml-4 u-danger text-sm font-medium\"><i class=\"fas fa-triangle-exclamation\"></i> {}</span>", t("adms_save_error")); }
                out += "\n    </form>\n\n    <div class=\"ui-card p-6 space-y-4\">\n        <h3 class=\"font-semibold u-text-1 border-b pb-3\">";
                out += &(t("adms_enf_title"));
                out += "</h3>\n        <div class=\"overflow-x-auto\"><table class=\"ui-table\">\n            <thead><tr class=\"text-left is-muted\"><th>";
                out += &(t("adms_enf_setting"));
                out += "</th><th>";
                out += &(t("adms_enf_value"));
                out += "</th><th>";
                out += &(t("adms_enf_status"));
                out += "</th></tr></thead>\n            <tbody>";
                out += &(nb_enforcement_rows(&l, s, &t));
                out += "</tbody>\n        </table></div>\n        <p class=\"text-xs u-text-2\">";
                out += &(t("adms_enf_note"));
                out += "</p>\n        <form method=\"POST\" action=\"/admin/settings/commission\" class=\"space-y-3\">\n            <label class=\"ui-label\" for=\"commissionSwitch\">";
                out += &(t("adms_comm_switch"));
                out += "</label>\n            <select id=\"commissionSwitch\" name=\"commission_enforcement_enabled\" class=\"ui-select\">\n                <option value=\"false\" ";
                out += &(if commission_on { String::new() } else { "selected".to_string() });
                out += ">";
                out += &(t("adms_comm_off"));
                out += "</option>\n                <option value=\"true\" ";
                out += &(if commission_on { "selected".to_string() } else { String::new() });
                out += ">";
                out += &(t("adms_comm_on"));
                out += "</option>\n            </select>\n            <div class=\"flex gap-2\">\n                <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 ";
                out += &(t("admin_2fa_stepup_placeholder"));
                out += "\" aria-label=\"";
                out += &(t("admin_2fa_stepup_placeholder"));
                out += "\" class=\"ui-input w-32 font-mono\">\n                <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("ap5_save_changes"));
                out += "</button>\n            </div>\n        </form>\n    </div>\n\n    <form method=\"POST\" action=\"/admin/settings/withdraw-policy\" class=\"ui-card p-6 space-y-5\">\n        <h3 class=\"font-semibold u-text-1 border-b pb-3\">";
                out += &(t("adms_wpolicy_section"));
                out += "</h3>\n        <div>\n            ";
                out += &(nb_field("post_reset_hold_hours", t("adms_wpolicy_cooldown"), "number", nb_present_val(s, "post_reset_hold_hours", json!(0)), Some("1"), Some("min=\"0\" max=\"720\" required")));
                out += "\n            <p class=\"text-xs u-text-2 mt-1.5\">";
                out += &(t("adms_wpolicy_cooldown_hint"));
                out += "</p>\n        </div>\n        <div class=\"flex gap-2\">\n            <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 ";
                out += &(t("admin_2fa_stepup_placeholder"));
                out += "\" aria-label=\"2FA\" class=\"ui-input w-32 font-mono\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("ap5_save_changes"));
                out += "</button>\n        </div>\n    </form>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 mb-4\">";
                out += &(t("adms_admin_list"));
                out += "</h3>\n        <form method=\"POST\" action=\"/admin/settings/admins/promote\" class=\"flex gap-2 mb-4\">\n            <input type=\"text\" name=\"username\" placeholder=\"";
                out += &(t("adms_add_placeholder"));
                out += "\" required class=\"ui-input flex-1\">\n            <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 ";
                out += &(t("admin_2fa_stepup_placeholder"));
                out += "\" aria-label=\"2FA\" class=\"ui-input w-32 font-mono\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("ap5_promote"));
                out += "</button>\n        </form>\n        <div class=\"overflow-x-auto\">\n            <table class=\"ui-table ui-table--cards\">\n                <thead><tr class=\"text-left is-muted\"><th class=\"\">";
                out += &(t("ap5_username"));
                out += "</th><th class=\"\">";
                out += &(t("ap5_email"));
                out += "</th><th class=\"\">";
                out += &(t("ap5_since"));
                out += "</th><th class=\"text-center is-center\">";
                out += &(t("ap5_action"));
                out += "</th></tr></thead>\n                <tbody>";
                out += &(nb_admin_rows(&l, &t));
                out += "</tbody>\n            </table>\n        </div>\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 mb-4\">";
                out += &(t("adms_2fa_heading"));
                out += "</h3>\n        <p class=\"text-sm u-text-2 mb-4\">";
                out += &(t("adms_2fa_desc"));
                out += "</p>\n        <a href=\"/admin/2fa/setup\" class=\"ui-btn ui-btn--primary gap-2\">\n            <i class=\"fas fa-shield-halved\"></i> ";
                out += &(t("adms_2fa_manage"));
                out += "\n        </a>\n    </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "settings", "title": t("ap5_platform_settings"), "active": "settings", "body": body}));
            format!("\n{out}\n")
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
        // admin/referrals
        let out = r("admin-referrals", json!({"lang":"en","summary":{"totalReferrals":10,"bonusPaidCount":4,"heldCount":1,"totalCommissionPaid":12345},
            "total":2,"page":2,"totalPages":3,"search":"a b","status":"pending","csrfToken":"tok",
            "referrals":[{"referrer_username":"<r1>","referrer_code":"C1","referred_username":"u2","referred_joined_at":"2026-01-02T00:00:00.000Z",
                "signup_bonus_paid":true,"first_deposit_done":true,"commission_earned":1500,"created_at":"2026-01-03T00:00:00.000Z",
                "reward_status":"pending_review","reward_id":77,"referrer_id":1,"referred_id":2}]}));
        assert!(out.contains("@&lt;r1&gt;") && out.contains("12,345") && out.contains("1,500"), "{out}");
        assert!(out.contains("/admin/referrals/77/approve") && out.contains("value=\"tok\""), "{out}");
        assert!(out.contains("page=1&search=a%20b&status=pending"), "{out}");
        // admin/games
        let out = r("admin-games", json!({"success":["<ok>"],"error":[],"totalGames":10,"activeGames":7,"total":10,"page":2,"totalPages":3,
            "selectedCategory":"hot","selectedStatus":"active","searchQ":"a b",
            "games":[{"id":5,"name":"<G>","slug":"s1","category":"slots","provider":"Jili","badge":"hot","is_active":true,"emoji":"🎲"},
                     {"id":6,"name":"H","slug":"s2","category":"live","provider":"","badge":"","is_active":false,"thumbnail_url":"/t.png"}]}));
        assert!(out.contains("ui-alert--success mb-4\">&lt;ok&gt;</div>"), "{out}");
        assert!(out.contains("data-edit-game=\"5\"") && out.contains("&lt;G&gt;") && out.contains("checked class=\"sr-only peer\""), "{out}");
        assert!(out.contains("/admin/games?category=hot&provider=all&badge=all&status=active&q=a%20b&page=1"), "{out}");
        assert!(out.contains("\"emoji\":\"🎲\"") && out.contains("id=\"gamesData\""), "{out}");
        let out = r("admin-games", json!({"games":[],"page":1,"totalPages":1,"totalGames":0,"activeGames":0,"total":0}));
        assert!(out.contains("colspan=\"8\""), "{out}");
        // admin/notification-template-form
        let out = r("admin-notification-template-form", json!({"tmpl":null,"error":"<bad>"}));
        assert!(out.contains("&lt;bad&gt;") && out.contains("name=\"channel\"") && out.contains("action=\"/admin/notification-templates\""), "{out}");
        let out = r("admin-notification-template-form", json!({"tmpl":{"id":9,"template_key":"otp","channel":"email","lang":"bn","name":"<N>","subject":"S","body":"B<x>","is_active":false}}));
        assert!(out.contains("action=\"/admin/notification-templates/9\"") && out.contains("value=\"&lt;N&gt;\"")
            && out.contains("B&lt;x&gt;") && out.contains("you@example.com") && out.contains("\"templateId\":9"), "{out}");
        assert!(!out.contains("name=\"is_active\" checked"), "{out}");
        // admin/settings
        let out = r("admin-settings", json!({"settings":{"site_name":"<Site>","min_deposit":"250","commission_enforcement_enabled":"true",
                "deposit_commission_percent":"2.5","maintenance_mode":true,"referral_slabs":"<slabs>"},
            "numberRules":{"SETTING_RULES":{"min_deposit":{"min":1,"max":10000000,"decimals":2},"min_withdraw":{"min":1,"max":10000000,"decimals":2},
                "max_daily_bets":{"min":0,"max":100000,"decimals":0},"deposit_commission_percent":{"min":0,"max":100,"decimals":2},
                "withdraw_commission_percent":{"min":0,"max":100,"decimals":2}},
                "SETTING_DEFAULTS":{"min_deposit":"100","min_withdraw":"200"}},
            "referralSlabs":[{"min":500,"amount":50}],"saved":true,"user":{"id":1},
            "admins":[{"id":1,"username":"boss","email":"b@x","created_at":"2026-01-02T00:00:00.000Z"},
                      {"id":2,"username":"<mod>","email":"","created_at":"2026-01-03T00:00:00.000Z"}]}));
        assert!(out.contains("value=\"&lt;Site&gt;\"") && out.contains("data-enforce=\"min_deposit\" data-on=\"1\"><td>"), "{out}");
        assert!(out.contains(">250</td>") && out.contains("data-enforce=\"deposit_commission_percent\" data-on=\"1\""), "{out}");
        assert!(out.contains("data-slab-min>500</td>") && out.contains("&lt;slabs&gt;") && out.contains("&lt;mod&gt;")
            && out.contains("/admin/settings/admins/2/demote"), "{out}");
        assert_eq!(crate::partials::name_for_path("/app/views/admin/referrals.ejs"), Some("admin-referrals"));
        assert_eq!(crate::partials::name_for_path("/app/views/admin/games.ejs"), Some("admin-games"));
        assert_eq!(crate::partials::name_for_path("/app/views/admin/notification-template-form.ejs"), Some("admin-notification-template-form"));
        assert_eq!(crate::partials::name_for_path("/app/views/admin/settings.ejs"), Some("admin-settings"));
    }
}

}

pub(crate) mod night3 {
//! night-batch-3 views_admin পেজ — native Rust rendering (partials.rs থেকে সরানো; helper duplicate, existing function অপরিবর্তিত)।
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
pub(crate) fn render(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                 t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "admin-backups" => {

let code_box = format!("<input type=\"text\" class=\"ui-input pm-2fa-input\" data-pm-2fa-row inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" placeholder=\"🔐 {}\" aria-label=\"{}\">",
    esc_html_q(&json!(t("admin_2fa_stepup_placeholder"))), esc_html_q(&json!(t("admin_2fa_stepup_label"))));
let code_field = "<input type=\"hidden\" name=\"twofa_code\" value=\"\" data-pm-2fa-target>";
let fmt_size = |v: &Value| -> String {
    let total = js_num(Some(v));
    if total == 0.0 || !total.is_finite() { return "0 B".into(); }
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let (mut i, mut n) = (0usize, total);
    while n >= 1024.0 && i < UNITS.len() - 1 { n /= 1024.0; i += 1; }
    format!("{n:.1} {}", UNITS[i])
};
let type_label = |kind: &Value| -> String {
    match kind.as_str() {
        Some("database") => format!("<span class=\"ui-badge ui-badge--brand\">{}</span>", t("ap5_database")),
        Some("uploads") => format!("<span class=\"ui-badge ui-badge--info\">{}</span>", t("ap5_uploads")),
        _ => format!("<span class=\"ui-badge ui-badge--warning\">{}</span>", t("ap5_config")),
    }
};
let row = |b: &Value| -> String {
    let status_badge = if get(b, "status").as_str() == Some("completed") {
        format!("<span class=\"u-success text-xs font-semibold\"><i class=\"fas fa-check-circle\"></i> {}</span>", t("ap5_completed"))
    } else {
        format!("<span class=\"u-danger text-xs font-semibold\" title=\"{}\"><i class=\"fas fa-triangle-exclamation\"></i> {}</span>",
            esc_html_q(&json!(or(get(b, "error_message"), ""))), t("ap5_failed"))
    };
    let id = js_str(b, "id");
    let actions = if get(b, "status").as_str() == Some("completed") {
        format!("<div class=\"flex gap-2 justify-end flex-wrap\">{code_box}<form class=\"js1\" method=\"POST\" action=\"/admin/backups/{id}/download\" data-pm-2fa-form>{code_field}<button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button></form><form class=\"js1\" method=\"POST\" action=\"/admin/backups/{id}/restore\" data-pm-2fa-form data-confirm=\"{} ({})।\">{code_field}<button type=\"submit\" class=\"ui-btn ui-btn--soft-brand ui-btn--sm\">{}</button></form><form class=\"js1\" method=\"POST\" action=\"/admin/backups/{id}/delete\" data-pm-2fa-form data-confirm=\"{}\">{code_field}<button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form></div>",
            t("ap5_download"), t("abk_restore_confirm"), esc_html_q(get(b, "type")), t("ap5_restore"),
            t("abk_delete_confirm"), t("ap5_delete"))
    } else {
        format!("{code_box}<form class=\"js1\" method=\"POST\" action=\"/admin/backups/{id}/delete\" data-pm-2fa-form data-confirm=\"{}\">{code_field}<button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form>",
            t("abk_delete_short"), t("ap5_delete"))
    };
    format!("<tr class=\"align-top\"><td class=\"\">{}</td><td class=\"font-mono is-muted u-mono\">{}</td><td class=\"is-muted\">{}</td><td class=\"\">{}<br>{}</td><td class=\"capitalize is-muted\">{}</td><td class=\"\">{status_badge}</td><td class=\"is-muted\">{}{}</td><td class=\"text-right is-right\">{actions}</td></tr>",
        type_label(get(b, "type")), esc_html_q(get(b, "filename")), fmt_size(get(b, "size_bytes")),
        if truthy(get(b, "encrypted")) {
            format!("<span class=\"u-success\"><i class=\"fas fa-lock\"></i> {}</span>", t("ap5_encrypted"))
        } else {
            format!("<span class=\"u-text-2\"><i class=\"fas fa-lock-open\"></i> {}</span>", t("ap5_unencrypted"))
        },
        if truthy(get(b, "compressed")) { format!("<span class=\"u-text-2\">{}</span>", t("ap5_compressed")) } else { String::new() },
        esc_html_q(get(b, "source")),
        us_date(b.get("created_at"), false),
        if truthy(get(b, "restored_at")) {
            format!("<div class=\"u-success mt-1\">{} {}</div>", t("ap5_restored"), us_date(b.get("restored_at"), false))
        } else { String::new() })
};
let backups = get(&l, "backups").as_array().cloned().unwrap_or_default();
let rows_joined: String = backups.iter().map(|b| row(b)).collect();
let rows = if rows_joined.is_empty() {
    format!("<tr><td colspan=\"8\" class=\"text-center is-center is-muted\">{}</td></tr>", t("abk_no_backups"))
} else { rows_joined };
let filter_type = get(&l, "filterType");

let body = { let mut out = String::new();
out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
out += &(t("abk_subtitle"));
out += "</p>\n        </div>\n        ";
out += &(if truthy(get(&l, "encryptionEnabled")) { format!("<span class=\"px-4 py-2 u-bg-success-soft u-success u-r-card text-sm font-semibold\"><i class=\"fas fa-lock\"></i> {}</span>", t("abk_enc_on")) } else { format!("<span class=\"px-4 py-2 u-bg-warning-soft u-warning u-r-card text-sm font-semibold\"><i class=\"fas fa-triangle-exclamation\"></i> {}</span>", t("abk_no_enc_key")) });
out += "\n    </div>\n\n    ";
out += &(if truthy(get(&l, "created")) { format!("<div class=\"mb-4 px-4 py-3 u-bg-success-soft u-success u-r-card text-sm font-medium\">✅ {} {}</div>", esc_html_q(get(&l, "created")), t("abk_created_suffix")) } else { String::new() });
out += "\n    ";
out += &(if truthy(get(&l, "restored")) { if truthy(get(&l, "skipped")) { format!("<div class=\"ui-alert ui-alert--warning mb-4\">⚠️ {} {} {} {}</div>", esc_html_q(get(&l, "restored")), t("abk_restore_partial_a"), esc_html_q(get(&l, "skipped")), t("abk_restore_partial_b")) } else { format!("<div class=\"mb-4 px-4 py-3 u-bg-brand-soft u-brand u-r-card text-sm font-medium\">✅ {} {}</div>", esc_html_q(get(&l, "restored")), t("abk_restore_done")) } } else { String::new() });
out += "\n    ";
out += &(if truthy(get(&l, "error")) { format!("<div class=\"mb-4 px-4 py-3 u-bg-danger-soft u-danger u-r-card text-sm font-medium\">❌ {}</div>", esc_html_q(get(&l, "error"))) } else { String::new() });
out += "\n\n    <form method=\"POST\" action=\"/admin/backups/create\">\n    <div class=\"mb-4\">\n        <input type=\"text\" name=\"twofa_code\" class=\"ui-input pm-2fa-input\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 ";
out += &(t("admin_2fa_stepup_placeholder"));
out += "\" aria-label=\"";
out += &(t("admin_2fa_stepup_label"));
out += "\">\n        <p class=\"text-xs u-text-2 mt-1\">";
out += &(t("abk_2fa_hint"));
out += "</p>\n    </div>\n    <div class=\"grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 mb-6\">\n            <button type=\"submit\" name=\"type\" value=\"database\" class=\"ui-btn ui-btn--secondary text-left ui-btn--block\">\n                <i class=\"fas fa-database u-brand text-xl\"></i>\n                <p class=\"font-semibold u-text-1 mt-2\">";
out += &(t("ap5_database_backup"));
out += "</p>\n                <p class=\"text-xs u-text-2 mt-1\">";
out += &(t("abk_manual_db"));
out += "</p>\n            </button>\n            <button type=\"submit\" name=\"type\" value=\"uploads\" class=\"ui-btn ui-btn--secondary text-left ui-btn--block\">\n                <i class=\"fas fa-folder u-info text-xl\"></i>\n                <p class=\"font-semibold u-text-1 mt-2\">";
out += &(t("ap5_uploads_backup"));
out += "</p>\n                <p class=\"text-xs u-text-2 mt-1\">";
out += &(t("abk_uploads"));
out += "</p>\n            </button>\n            <button type=\"submit\" name=\"type\" value=\"config\" class=\"ui-btn ui-btn--secondary text-left ui-btn--block\">\n                <i class=\"fas fa-gear u-warning text-xl\"></i>\n                <p class=\"font-semibold u-text-1 mt-2\">";
out += &(t("ap5_config_backup"));
out += "</p>\n                <p class=\"text-xs u-text-2 mt-1\">";
out += &(t("abk_config"));
out += "</p>\n            </button>\n            <button type=\"submit\" name=\"type\" value=\"all\" class=\"ui-btn ui-btn--primary text-left ui-btn--block\">\n                <i class=\"fas fa-shield-halved text-xl\"></i>\n                <p class=\"font-semibold mt-2\">";
out += &(t("ap5_full_backup"));
out += "</p>\n                <p class=\"text-xs u-brand mt-1\">";
out += &(t("abk_all_three"));
out += "</p>\n            </button>\n    </div>\n    </form>\n    <form method=\"POST\" action=\"/admin/backups/upload\" enctype=\"multipart/form-data\" data-file-form class=\"ui-card p-4 mb-4\">\n        <p class=\"font-semibold u-text-1\">";
out += &(t("abk_upload_title"));
out += "</p>\n        <p class=\"text-xs u-text-2 mt-1 mb-3\">";
out += &(t("abk_upload_hint"));
out += "</p>\n        <div class=\"flex gap-2 flex-wrap items-center\">\n            <input type=\"text\" name=\"twofa_code\" class=\"ui-input pm-2fa-input\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 ";
out += &(t("admin_2fa_stepup_placeholder"));
out += "\" aria-label=\"";
out += &(t("admin_2fa_stepup_label"));
out += "\">\n            <input type=\"file\" name=\"file\" required class=\"text-xs\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">";
out += &(t("abk_upload_btn"));
out += "</button>\n        </div>\n    </form>\n    <p class=\"ui-alert ui-alert--warning mb-4\" id=\"pm-2fa-missing\" hidden>";
out += &(t("abk_2fa_hint"));
out += "</p>\n\n    <div class=\"flex gap-2 mb-4\">\n        <a href=\"/admin/backups\" class=\"px-4 py-2 u-r-ctl text-sm font-medium ";
out += &(if truthy(filter_type) { "u-bg-card border u-text-2".to_string() } else { "u-bg-elevated u-text-1".to_string() });
out += "\">";
out += &(t("adm_all"));
out += "</a>\n        <a href=\"/admin/backups?type=database\" class=\"px-4 py-2 u-r-ctl text-sm font-medium ";
out += &(if filter_type.as_str() == Some("database") { "u-bg-elevated u-text-1".to_string() } else { "u-bg-card border u-text-2".to_string() });
out += "\">";
out += &(t("ap5_database"));
out += "</a>\n        <a href=\"/admin/backups?type=uploads\" class=\"px-4 py-2 u-r-ctl text-sm font-medium ";
out += &(if filter_type.as_str() == Some("uploads") { "u-bg-elevated u-text-1".to_string() } else { "u-bg-card border u-text-2".to_string() });
out += "\">";
out += &(t("ap5_uploads"));
out += "</a>\n        <a href=\"/admin/backups?type=config\" class=\"px-4 py-2 u-r-ctl text-sm font-medium ";
out += &(if filter_type.as_str() == Some("config") { "u-bg-elevated u-text-1".to_string() } else { "u-bg-card border u-text-2".to_string() });
out += "\">";
out += &(t("ap5_config"));
out += "</a>\n    </div>\n\n    <p class=\"text-sm u-text-2 mb-3\">";
out += &(t("abk_list_hint"));
out += "</p>\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_type"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_filename"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_size"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_security"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_source"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_status"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_date"));
out += "</th>\n                    <th class=\"text-right is-right is-muted\">";
out += &(t("ap5_actions"));
out += "</th>\n                </tr>\n            </thead>\n            <tbody>";
out += &(rows.clone());
out += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"u-bg-subtle border u-border u-r-card p-5 text-sm u-text-2 mt-6\">\n        <p class=\"font-semibold u-text-1 mb-2\">";
out += &(t("abk_note"));
out += "</p>\n        <ul class=\"list-disc list-inside space-y-1\">\n            <li>";
out += &(t("abk_note_1"));
out += "</li>\n            <li>";
out += &(t("abk_note_2"));
out += "</li>\n            <li>";
out += &(t("abk_note_4"));
out += "</li>\n        </ul>\n    </div>\n</div>\n<script src=\"/js/views/payment-admin-2fa.js\"></script>\n<script src=\"/js/views/admin-file-form.js\"></script>\n";
out };
let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "backups", "title": t("ap5_backup_restore"), "active": "backups", "body": body}));
format!("\n{out}\n")
        }
        "admin-cron-jobs" => {

let jobs = get(&l, "jobs").as_array().cloned().unwrap_or_default();
let en = get(&l, "lang").as_str() == Some("en");
let when = |v: Option<&Value>| if en { gb_datetime(v) } else { locale_date(v, false) };
let mut out = String::new();
out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "cron-jobs", "part": "open", "title": t("admin_title_cron_jobs"), "active": "cron-jobs", "pageHeader": {"phTitle": "Cron Jobs Monitor", "phSubtitle": t("acj_sub")}}));
out += "\n  \n    \n    \n      \n      \n\n      ";
if get(&l, "success").as_array().is_some_and(|a| !a.is_empty()) {
out += "\n        ";
for m in get(&l, "success").as_array().cloned().unwrap_or_default() { let m = &m;
out += "<div class=\"flash-box flash-success\">";
out += &(esc(m));
out += "</div>";
}
out += "\n      ";
}
out += "\n      ";
if get(&l, "error").as_array().is_some_and(|a| !a.is_empty()) {
out += "\n        ";
for m in get(&l, "error").as_array().cloned().unwrap_or_default() { let m = &m;
out += "<div class=\"flash-box flash-error\">";
out += &(esc(m));
out += "</div>";
}
out += "\n      ";
}
out += "\n\n      <div class=\"u-grid u-grid--kpi dz24-1\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
out += &(te("admin_stat_total_jobs"));
out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz24-2\">";
out += &(jobs.len().to_string());
out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
out += &(te("admin_status_active"));
out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz24-3\">";
out += &(jobs.iter().filter(|j| truthy(get(j, "enabled"))).count().to_string());
out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
out += &(te("admin_stat_last_run_failed"));
out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz24-4\">";
out += &(jobs.iter().filter(|j| get(j, "last_status").as_str() == Some("error")).count().to_string());
out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
out += &(te("admin_stat_dead_jobs"));
out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz24-5\">";
out += &(jobs.iter().filter(|j| truthy(get(j, "isDead"))).count().to_string());
out += "</div></div>\n      </div>\n\n      <div class=\"ui-card__head dz24-6\">";
out += &(te("admin_all_scheduled_jobs"));
out += "</div>\n\n      ";
for job in &jobs {
out += "\n        <div class=\"cron-job-card ";
out += &(esc(&json!(if truthy(get(job, "enabled")) { "" } else { "disabled" })));
out += " ";
out += &(esc(&json!(if truthy(get(job, "isDead")) { "dead" } else { "" })));
out += "\">\n          <div class=\"dz24-7\">\n            <div>\n              <div class=\"dz24-8\">\n                <i class=\"fas fa-clock dz24-2\"></i> ";
out += &(esc(get(job, "label")));
out += "\n                ";
if truthy(get(job, "isDead")) {
out += "<span class=\"ui-badge ui-badge--danger\">";
out += &(te("admin_status_dead"));
out += "</span>";
}
out += "\n                ";
if truthy(get(job, "enabled")) {
out += "<span class=\"ui-badge ui-badge--success\">";
out += &(te("admin_status_active"));
out += "</span>";
} else {
out += "<span class=\"ui-badge ui-badge--danger\">";
out += &(te("admin_status_inactive"));
out += "</span>";
}
out += "\n                ";
if get(job, "last_status").as_str() == Some("success") {
out += "<span class=\"ui-badge ui-badge--success\">";
out += &(te("admin_last_run_success"));
out += "</span>";
} else if get(job, "last_status").as_str() == Some("error") {
out += "<span class=\"ui-badge ui-badge--danger\">";
out += &(te("admin_last_run_failure"));
out += "</span>";
} else {
out += "<span class=\"ui-badge ui-badge--warning\">";
out += &(te("admin_never_run"));
out += "</span>";
}
out += "\n              </div>\n              <div class=\"dz24-9\">";
out += &(esc(get(job, "description")));
out += "</div>\n            </div>\n          </div>\n\n          <div class=\"cron-meta\">\n            <div>";
out += &(te("admin_col_interval"));
out += "<b>";
out += &(esc(&json!(num_str((js_num(job.get("interval_ms")) / 60000.0).round()))));
out += " ";
out += &(te("acj_minutes"));
out += "</b></div>\n            <div>";
out += &(te("admin_col_max_retries"));
out += "<b>";
out += &(esc(get(job, "max_retries")));
out += "</b></div>\n            <div>";
out += &(te("admin_col_last_run"));
out += "<b>";
out += &(esc(&json!(if truthy(get(job, "last_run_at")) { when(job.get("last_run_at")) } else { "—".into() })));
out += "</b></div>\n            <div>";
out += &(te("admin_col_next_run"));
out += "<b>";
out += &(esc(&json!(if truthy(get(job, "next_run_at")) { when(job.get("next_run_at")) } else { "—".into() })));
out += "</b></div>\n            <div>";
out += &(te("admin_col_last_attempts"));
out += "<b>";
out += &(esc(&json!(or(get(job, "last_attempts"), "—"))));
out += "</b></div>\n          </div>\n\n          ";
if truthy(get(job, "last_message")) {
out += "\n            <div class=\"cron-msg";
out += &(esc(&json!(if get(job, "last_status").as_str() == Some("error") { " u-danger" } else { " u-text-2" })));
out += "\">\n              ";
out += &(esc(get(job, "last_message")));
out += "\n            </div>\n          ";
}
out += "\n\n          <div class=\"cron-actions\">\n            <form class=\"dz24-10\" method=\"POST\" action=\"/admin/cron-jobs/";
out += &(esc(get(job, "key")));
out += "/run\">\n              <button type=\"submit\" class=\"ui-btn--sm dz24-11\" ";
out += &(esc(&json!(if truthy(get(job, "isDead")) { "disabled" } else { "" })));
out += "><i class=\"fas fa-play\"></i> ";
out += &(te("admin_btn_run_now"));
out += "</button>\n            </form>\n            ";
if truthy(get(job, "enabled")) {
out += "\n              <form class=\"dz24-10\" method=\"POST\" action=\"/admin/cron-jobs/";
out += &(esc(get(job, "key")));
out += "/toggle\">\n                <input type=\"hidden\" name=\"enabled\" value=\"false\">\n                <button type=\"submit\" class=\"ui-btn--sm dz24-12\">";
out += &(te("admin_btn_deactivate"));
out += "</button>\n              </form>\n            ";
} else {
out += "\n              <form class=\"dz24-10\" method=\"POST\" action=\"/admin/cron-jobs/";
out += &(esc(get(job, "key")));
out += "/toggle\">\n                <input type=\"hidden\" name=\"enabled\" value=\"true\">\n                <button type=\"submit\" class=\"ui-btn--sm dz24-13\" ";
out += &(esc(&json!(if truthy(get(job, "isDead")) { "disabled" } else { "" })));
out += ">";
out += &(te("admin_btn_activate"));
out += "</button>\n              </form>\n            ";
}
out += "\n            <a href=\"/admin/cron-jobs/";
out += &(esc(get(job, "key")));
out += "/logs\" class=\"ui-btn--sm dz24-14\"><i class=\"fas fa-history\"></i> ";
out += &(te("admin_btn_view_history"));
out += "</a>\n          </div>\n        </div>\n      ";
}
out += "\n\n      <div class=\"ui-card dz24-15\">\n        <div class=\"ui-card__head\">";
out += &(te("admin_recent_execution_log"));
out += "</div>\n        <div class=\"dz24-16\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>";
out += &(te("admin_col_job"));
out += "</th><th>";
out += &(te("admin_col_status"));
out += "</th><th>";
out += &(te("admin_col_attempts"));
out += "</th><th>";
out += &(te("admin_col_duration"));
out += "</th><th>";
out += &(te("admin_col_triggered_by"));
out += "</th><th>";
out += &(te("admin_col_message"));
out += "</th><th>";
out += &(te("admin_col_time"));
out += "</th></tr></thead>\n            <tbody>\n              ";
if get(&l, "recentLogs").as_array().is_some_and(|a| !a.is_empty()) {
out += "\n                ";
for lg in get(&l, "recentLogs").as_array().cloned().unwrap_or_default() { let lg = &lg;
out += "\n                  <tr>\n                    <td class=\"dz24-17\">";
out += &(esc(get(lg, "job_key")));
out += "</td>\n                    <td><span class=\"ui-badge ";
out += &(esc(&json!(if get(lg, "status").as_str() == Some("success") { "ui-badge--success" } else { "ui-badge--danger" })));
out += "\">";
out += &(esc(get(lg, "status")));
out += "</span></td>\n                    <td>";
out += &(esc(get(lg, "attempts")));
out += "</td>\n                    <td>";
out += &(esc(get(lg, "duration_ms")));
out += "ms</td>\n                    <td class=\"dz24-18\">";
out += &(esc(get(lg, "triggered_by")));
out += "</td>\n                    <td class=\"dz24-19\">";
out += &(esc(get(lg, "message")));
out += "</td>\n                    <td class=\"dz24-18\">";
out += &(esc(&json!(when(lg.get("started_at")))));
out += "</td>\n                  </tr>\n                ";
}
out += "\n              ";
} else {
out += "\n                <tr><td class=\"dz24-20\" colspan=\"7\">";
out += &(te("admin_empty_logs_yet"));
out += "</td></tr>\n              ";
}
out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n    \n  \n";
out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
out += "\n";
out
        }
        "admin-duplicate-accounts" => {

let f = get(&l, "filters");
let qs = || ["status", "min_score", "user_id"].iter()
    .map(|k| format!("{k}={}", encode_uri(&or(get(f, k), "")))).collect::<Vec<_>>().join("&");
let score_badge = |score: &Value| -> String {
    let s = js_num(Some(score));
    let s = if s.is_nan() || s == 0.0 { 0.0 } else { s };
    let cls = if s >= 70.0 { "u-bg-danger-soft u-danger" } else if s >= 40.0 { "u-bg-warning-soft u-warning" } else { "u-bg-elevated u-text-2" };
    format!("<span class=\"px-3 py-1 text-xs font-bold rounded-full {cls}\">{} / 100</span>", num_str(s))
};
let status_badge = |status: &Value| -> String {
    let cls = match status.as_str() {
        Some("reviewed") => "u-bg-success-soft u-success",
        Some("dismissed") => "u-bg-elevated u-text-2",
        _ => "u-bg-brand-soft u-brand",
    };
    format!("<span class=\"px-2.5 py-1 text-xs font-semibold rounded-full {cls}\">{}</span>", esc_html_q(status))
};
let log_row = |lg: &Value| -> String {
    let user_label = if truthy(get(lg, "username")) {
        format!("{} <span class=\"u-text-2\">(#{})</span>", esc_html_q(get(lg, "username")), js_str(lg, "user_id"))
    } else { format!("#{}", js_str(lg, "user_id")) };
    let actions = if get(lg, "status").as_str() == Some("open") {
        format!("<div class=\"flex gap-1.5 justify-center\"><form class=\"js1\" method=\"POST\" action=\"/admin/duplicate-accounts/{}/review\"><input type=\"hidden\" name=\"action\" value=\"reviewed\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">{}</button></form><form class=\"js1\" method=\"POST\" action=\"/admin/duplicate-accounts/{}/review\"><input type=\"hidden\" name=\"action\" value=\"dismiss\"><button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button></form></div>",
            js_str(lg, "id"), t("ap5_reviewed"), js_str(lg, "id"), t("ap5_dismiss"))
    } else {
        format!("<span class=\"text-xs u-text-2\">{}</span>",
            if truthy(get(lg, "reviewed_at")) { us_date(lg.get("reviewed_at"), false) } else { "-".into() })
    };
    let match_label = get(lg, "match_types").as_array().cloned().unwrap_or_default().iter()
        .map(|ty| match ty.as_str() {
            Some("shared_device") => t("adu_device"),
            Some("shared_ip") => "IP".into(),
            Some("shared_browser") => t("adu_browser"),
            Some("shared_payment_account") => t("adu_payment"),
            _ => text(ty),
        }).collect::<Vec<_>>().join(", ");
    let matched = get(lg, "matched_user_ids").as_array().cloned().unwrap_or_default().iter()
        .map(|id| format!("<a href=\"/admin/users/{}\" class=\"u-brand hover:underline\">#{}</a>", text(id), text(id)))
        .collect::<Vec<_>>().join(", ");
    format!("<tr class=\"align-top\"><td class=\"\"><a href=\"/admin/users/{}\" class=\"font-semibold u-brand hover:underline\">{user_label}</a></td><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"\">{matched}</td><td class=\"max-w-sm is-muted\">{}</td><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"text-center is-center\">{actions}</td></tr>",
        js_str(lg, "user_id"), score_badge(get(lg, "risk_score")),
        esc_html_q(&json!(match_label)), esc_html_q(get(lg, "reason")),
        status_badge(get(lg, "status")), us_date(lg.get("created_at"), false))
};
let logs = get(&l, "logs").as_array().cloned().unwrap_or_default();
let rows_joined: String = logs.iter().map(|lg| log_row(lg)).collect();
let rows = if rows_joined.is_empty() {
    format!("<tr><td colspan=\"8\" class=\"text-center is-center is-muted\">{}</td></tr>", t("adu_no_flags"))
} else { rows_joined };
let page = js_num(l.get("page"));
let total_pages = js_num(l.get("totalPages"));

let body = { let mut out = String::new();
out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
out += &(js_replace(&t("adu_subtitle"), "{n}", &or(get(&l, "total"), "0")));
out += "</p>\n        </div>\n        <form method=\"POST\" action=\"/admin/duplicate-accounts/scan\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--primary\">\n                <i class=\"fas fa-magnifying-glass mr-1.5\"></i> ";
out += &(t("adu_scan_now"));
out += "\n            </button>\n        </form>\n    </div>\n\n    <form method=\"GET\" action=\"/admin/duplicate-accounts\" class=\"flex flex-wrap gap-3 mb-6\">\n        <select name=\"status\" class=\"ui-select\">\n            <option value=\"\">";
out += &(t("ash_all_status"));
out += "</option>\n            <option value=\"open\" ";
out += &(if get(f, "status").as_str() == Some("open") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_open"));
out += "</option>\n            <option value=\"reviewed\" ";
out += &(if get(f, "status").as_str() == Some("reviewed") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_reviewed"));
out += "</option>\n            <option value=\"dismissed\" ";
out += &(if get(f, "status").as_str() == Some("dismissed") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_dismissed"));
out += "</option>\n        </select>\n        <select name=\"min_score\" class=\"ui-select\">\n            <option value=\"\">";
out += &(t("adu_all_risk_score"));
out += "</option>\n            <option value=\"70\" ";
out += &(if get(f, "min_score").as_str() == Some("70") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_high_70"));
out += "</option>\n            <option value=\"40\" ";
out += &(if get(f, "min_score").as_str() == Some("40") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_medium_40"));
out += "</option>\n        </select>\n        <input type=\"text\" name=\"user_id\" value=\"";
out += &(esc_html_q(&json!(or(get(f, "user_id"), ""))));
out += "\" placeholder=\"";
out += &(t("adu_user_id"));
out += "\"\n               class=\"ui-input w-32\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
out += &(t("ash_filter"));
out += "</button>\n        ";
out += &(if truthy(get(f, "status")) || truthy(get(f, "min_score")) || truthy(get(f, "user_id")) { format!("<a href=\"/admin/duplicate-accounts\" class=\"ui-btn ui-btn--secondary\">{}</a>", t("ash_reset")) } else { String::new() });
out += "\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_user"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_risk_score"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_match_types"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_matched_accounts"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_reason"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_status"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_date"));
out += "</th>\n                    <th class=\"text-center is-center is-muted\">";
out += &(t("ap5_actions"));
out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
out += &(rows.clone());
out += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3 mt-6\">\n        ";
out += &(if page > 1.0 { format!("<a href=\"/admin/duplicate-accounts?page={}&{}\" class=\"ui-btn ui-btn--secondary\">← {}</a>", num_str(page - 1.0), qs(), t("ash_prev_page")) } else { String::new() });
out += "\n        <span class=\"px-4 py-2 text-sm u-text-2\">";
out += &(js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))));
out += "</span>\n        ";
out += &(if page < total_pages { format!("<a href=\"/admin/duplicate-accounts?page={}&{}\" class=\"ui-btn ui-btn--secondary\">{} →</a>", num_str(page + 1.0), qs(), t("ash_next_page")) } else { String::new() });
out += "\n    </div>\n</div>\n";
out };
let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "duplicate-accounts", "title": t("ap5_duplicate_account_detection"), "active": "duplicate-accounts", "body": body}));
format!("\n{out}\n")
        }
        "admin-fraud-logs" => {

let f = get(&l, "filters");
let qs = || ["risk_level", "status", "user_id", "from", "to"].iter()
    .map(|k| format!("{k}={}", encode_uri(&or(get(f, k), "")))).collect::<Vec<_>>().join("&");
let risk_badge = |level: &Value| -> String {
    let cls = match level.as_str() {
        Some("high") => "u-bg-danger-soft u-danger",
        Some("medium") => "u-bg-warning-soft u-warning",
        _ => "u-bg-elevated u-text-2",
    };
    format!("<span class=\"px-3 py-1 text-xs font-bold rounded-full {cls}\">{}</span>",
        esc_html_q(&json!(or(level, "").to_uppercase())))
};
let status_badge = |status: &Value| -> String {
    let cls = match status.as_str() {
        Some("reviewed") => "u-bg-success-soft u-success",
        Some("dismissed") => "u-bg-elevated u-text-2",
        _ => "u-bg-brand-soft u-brand",
    };
    format!("<span class=\"px-2.5 py-1 text-xs font-semibold rounded-full {cls}\">{}</span>", esc_html_q(status))
};
let log_row = |lg: &Value| -> String {
    let user_label = if truthy(get(lg, "username")) {
        format!("{} <span class=\"u-text-2\">(#{})</span>", esc_html_q(get(lg, "username")), js_str(lg, "user_id"))
    } else { format!("#{}", js_str(lg, "user_id")) };
    let actions = if get(lg, "status").as_str() == Some("open") {
        format!("<div class=\"flex gap-1.5 justify-center\"><form class=\"js1\" method=\"POST\" action=\"/admin/fraud-logs/{}/review\"><input type=\"hidden\" name=\"action\" value=\"reviewed\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">{}</button></form><form class=\"js1\" method=\"POST\" action=\"/admin/fraud-logs/{}/review\"><input type=\"hidden\" name=\"action\" value=\"dismiss\"><button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button></form></div>",
            js_str(lg, "id"), t("ap5_reviewed"), js_str(lg, "id"), t("ap5_dismiss"))
    } else {
        format!("<span class=\"text-xs u-text-2\">{}</span>",
            if truthy(get(lg, "reviewed_at")) { us_date(lg.get("reviewed_at"), false) } else { "-".into() })
    };
    format!("<tr class=\"align-top\"><td class=\"\"><a href=\"/admin/users/{}\" class=\"font-semibold u-brand hover:underline\">{user_label}</a></td><td class=\"\">{}</td><td class=\"max-w-md is-muted\">{}</td><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"text-center is-center\">{actions}</td></tr>",
        js_str(lg, "user_id"), risk_badge(get(lg, "risk_level")), esc_html_q(get(lg, "reason")),
        status_badge(get(lg, "status")), us_date(lg.get("created_at"), false))
};
let logs = get(&l, "logs").as_array().cloned().unwrap_or_default();
let rows_joined: String = logs.iter().map(|lg| log_row(lg)).collect();
let rows = if rows_joined.is_empty() {
    format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("afl_no_flags"))
} else { rows_joined };
let page = js_num(l.get("page"));
let total_pages = js_num(l.get("totalPages"));

let body = { let mut out = String::new();
out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
out += &(js_replace(&t("afl_subtitle"), "{n}", &or(get(&l, "total"), "0")));
out += "</p>\n        </div>\n    </div>\n\n    <form method=\"GET\" action=\"/admin/fraud-logs\" class=\"flex flex-wrap gap-3 mb-6\">\n        <select name=\"risk_level\" class=\"ui-select\">\n            <option value=\"\">";
out += &(t("ash_all_risk"));
out += "</option>\n            <option value=\"high\" ";
out += &(if get(f, "risk_level").as_str() == Some("high") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_high"));
out += "</option>\n            <option value=\"medium\" ";
out += &(if get(f, "risk_level").as_str() == Some("medium") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_medium"));
out += "</option>\n            <option value=\"low\" ";
out += &(if get(f, "risk_level").as_str() == Some("low") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_low"));
out += "</option>\n        </select>\n        <select name=\"status\" class=\"ui-select\">\n            <option value=\"\">";
out += &(t("ash_all_status"));
out += "</option>\n            <option value=\"open\" ";
out += &(if get(f, "status").as_str() == Some("open") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_open"));
out += "</option>\n            <option value=\"reviewed\" ";
out += &(if get(f, "status").as_str() == Some("reviewed") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_reviewed"));
out += "</option>\n            <option value=\"dismissed\" ";
out += &(if get(f, "status").as_str() == Some("dismissed") { "selected".into() } else { String::new() });
out += ">";
out += &(t("ap5_dismissed"));
out += "</option>\n        </select>\n        <input type=\"text\" name=\"user_id\" value=\"";
out += &(esc_html_q(&json!(or(get(f, "user_id"), ""))));
out += "\" placeholder=\"";
out += &(t("ash_user_id"));
out += "\"\n               class=\"ui-input w-32\">\n        <input type=\"date\" name=\"from\" value=\"";
out += &(esc_html_q(&json!(or(get(f, "from"), ""))));
out += "\" class=\"ui-input\">\n        <input type=\"date\" name=\"to\" value=\"";
out += &(esc_html_q(&json!(or(get(f, "to"), ""))));
out += "\" class=\"ui-input\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
out += &(t("ash_filter"));
out += "</button>\n        ";
out += &(if truthy(get(f, "risk_level")) || truthy(get(f, "status")) || truthy(get(f, "user_id")) || truthy(get(f, "from")) || truthy(get(f, "to")) { format!("<a href=\"/admin/fraud-logs\" class=\"ui-btn ui-btn--secondary\">{}</a>", t("ash_reset")) } else { String::new() });
out += "\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_user"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_risk"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_reason"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_status"));
out += "</th>\n                    <th class=\"text-left is-muted\">";
out += &(t("ap5_date"));
out += "</th>\n                    <th class=\"text-center is-center is-muted\">";
out += &(t("ap5_actions"));
out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
out += &(rows.clone());
out += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3 mt-6\">\n        ";
out += &(if page > 1.0 { format!("<a href=\"/admin/fraud-logs?page={}&{}\" class=\"ui-btn ui-btn--secondary\">← {}</a>", num_str(page - 1.0), qs(), t("ash_prev_page")) } else { String::new() });
out += "\n        <span class=\"px-4 py-2 text-sm u-text-2\">";
out += &(js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))));
out += "</span>\n        ";
out += &(if page < total_pages { format!("<a href=\"/admin/fraud-logs?page={}&{}\" class=\"ui-btn ui-btn--secondary\">{} →</a>", num_str(page + 1.0), qs(), t("ash_next_page")) } else { String::new() });
out += "\n    </div>\n</div>\n";
out };
let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "fraud-logs", "title": t("ap5_fraud_log"), "active": "fraud-logs", "body": body}));
format!("\n{out}\n")
        }
        "admin-integrations" => {

let rep = get(&l, "report");
let integrations = get(rep, "integrations").as_array().cloned().unwrap_or_default();
let fmt = |v: &Value| -> String {
    if truthy(v) {
        format!("{} UTC", esc_html_q(&json!(iso_time(v).replace('T', " ").chars().take(19).collect::<String>())))
    } else {
        format!("<span class=\"u-text-2\">{}</span>", t("aci_never"))
    }
};
let cfg_badge = |v: Option<&Value>| -> String {
    match v {
        None | Some(Value::Null) => format!("<span class=\"ui-badge ui-badge--neutral\">{}</span>", t("aci_no_heartbeat")),
        Some(x) if truthy(x) => format!("<span class=\"ui-badge ui-badge--success\">{}</span>", t("aci_configured")),
        _ => format!("<span class=\"ui-badge ui-badge--danger\">{}</span>", t("aci_not_configured")),
    }
};
let brk = |b: &Value| -> String {
    if !truthy(b) { return t("aci_breaker_none"); }
    let (cls, key) = match get(b, "state").as_str() {
        Some("open") => ("u-bg-danger-soft u-danger", "aci_breaker_open"),
        Some("half_open") => ("u-bg-warning-soft u-warning", "aci_breaker_half_open"),
        _ => ("u-bg-success-soft u-success", "aci_breaker_closed"),
    };
    format!("<span class=\"px-2 py-0.5 u-r-ctl text-xs font-semibold {cls}\">{}</span>", t(key))
};
let auth_badge = |i: &Value| -> String {
    let a = get(i, "authError");
    if !truthy(a) || !truthy(get(a, "active")) { return String::new(); }
    format!("<div class=\"mt-1\"><span class=\"ui-badge ui-badge--danger\" data-auth-error=\"1\" title=\"{}\">{}{}</span><div class=\"text-xs u-text-2\">{}: {} · {} {}</div></div>",
        esc_html_q(&json!(t("aci_auth_error_hint"))), esc_html_q(&json!(t("aci_auth_error"))),
        if truthy(get(a, "status")) { format!(" (HTTP {})", num_str(js_num(a.get("status")))) } else { String::new() },
        esc_html_q(&json!(t("aci_auth_error_last"))), fmt(get(a, "lastAt")),
        num_str(js_num(a.get("count"))), esc_html_q(&json!(t("aci_auth_error_count"))))
};
let csrf = esc_html_q(&json!(or(get(&l, "csrfToken"), "")));
let susp = |i: &Value| -> String {
    let s = get(i, "suspend");
    if !truthy(get(s, "suspendable")) {
        return format!("<span class=\"text-xs u-text-2\">{}</span>", t("aci_not_suspendable"));
    }
    let mut out = if truthy(get(s, "suspended")) {
        let reason = match get(s, "reason").as_str() {
            Some("breaker_open") => t("aci_suspend_reason_breaker_open"),
            Some("consecutive_failures") => t("aci_suspend_reason_consecutive_failures"),
            Some("error_rate") => t("aci_suspend_reason_error_rate"),
            Some("rate_limited") => t("aci_suspend_reason_rate_limited"),
            Some("manual") => t("aci_suspend_reason_manual"),
            _ => or(get(s, "reason"), ""),
        };
        format!("<div><span class=\"ui-badge ui-badge--danger\">{}</span> <span class=\"text-xs u-text-2\">({})</span></div><div class=\"text-xs u-text-2 mt-1\">{} {}</div><div class=\"text-xs u-text-2\">{}: {}</div>{}",
            t("aci_suspend_on"),
            esc_html_q(&json!(if get(s, "source").as_str() == Some("manual") { t("aci_suspend_src_manual") } else { t("aci_suspend_src_auto") })),
            t("aci_suspend_since"), fmt(get(s, "since")), t("aci_suspend_why"), esc_html_q(&json!(reason)),
            if truthy(get(s, "detail")) { format!("<div class=\"text-xs u-text-2 break-words\">{}</div>", esc_html_q(get(s, "detail"))) } else { String::new() })
    } else {
        format!("<span class=\"ui-badge ui-badge--success\">{}</span>", t("aci_suspend_off"))
    };
    if truthy(get(s, "suspendCount")) {
        out += &format!("<div class=\"text-xs u-text-2\">{}: {}</div>", t("aci_suspend_count"), num_str(js_num(s.get("suspendCount"))));
    }
    if truthy(get(&l, "canManage")) {
        let suspended = truthy(get(s, "suspended"));
        out += &format!("<form method=\"POST\" action=\"/admin/integrations/{}/{}\" class=\"mt-1\"><input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\"><button type=\"submit\" class=\"px-2 py-1 u-r-ctl text-xs font-semibold {}\">{}</button></form>",
            encode_uri(&js_str(i, "id")), if suspended { "resume" } else { "suspend" },
            if suspended { "u-bg-success-soft u-success" } else { "u-bg-danger-soft u-danger" },
            t(if suspended { "aci_btn_resume" } else { "aci_btn_suspend" }));
    }
    out
};
let mut rows = String::new();
for g in ["sports", "casino", "payment", "messaging"] {
    let items: Vec<&Value> = integrations.iter().filter(|i| get(i, "group").as_str() == Some(g)).collect();
    if items.is_empty() { continue; }
    rows += &format!("<tr class=\"\"><td colspan=\"8\" class=\"is-muted u-strong\">{}</td></tr>", t(&format!("aci_group_{g}")));
    for i in items {
        rows += &format!("<tr class=\"align-top\"><td class=\"\">{}<div class=\"text-xs u-text-2 font-mono\">{}</div>{}</td><td class=\"\">{}</td><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"is-muted\">{}</td><td class=\"max-w-xs break-words is-muted\">{}</td><td class=\"\">{} / {}</td><td class=\"\">{}</td></tr>",
            esc_html_q(get(i, "label")), esc_html_q(get(i, "id")), auth_badge(i),
            cfg_badge(get(i, "configured").get("web")), cfg_badge(get(i, "configured").get("worker")),
            fmt(get(i, "lastSuccessAt")), fmt(get(i, "lastErrorAt")),
            if truthy(get(i, "lastError")) { esc_html_q(get(i, "lastError")) } else { "<span class=\"u-text-2\">—</span>".into() },
            brk(get(get(i, "breaker"), "web")), brk(get(get(i, "breaker"), "worker")), susp(i));
    }
}
let proc_rows: String = get(rep, "processes").as_array().cloned().unwrap_or_default().iter().map(|p| {
    format!("<li class=\"text-xs u-text-2\"><span class=\"font-semibold\">{}</span> {} · {} {} · {} {}</li>",
        esc_html_q(get(p, "role")),
        if truthy(get(p, "online")) { format!("<span class=\"u-success\">{}</span>", t("aci_online")) }
        else { format!("<span class=\"u-danger\">{}</span>", t("aci_offline")) },
        t("aci_process_booted"), fmt(get(p, "bootedAt")), t("aci_process_seen"), fmt(get(p, "lastSeen")))
}).collect();

let body = { let mut out = String::new();
out += "\n<div class=\"max-w-7xl mx-auto\">\n  <div class=\"mb-6\">\n    <p class=\"u-text-2 mt-1 text-sm\">";
out += &(t("aci_subtitle"));
out += "</p>\n  </div>\n  <div class=\"mb-6 px-4 py-3 u-r-card u-bg-warning-soft u-warning text-sm\"><i class=\"fas fa-triangle-exclamation\"></i> ";
out += &(t("aci_restart_note"));
out += "</div>\n  ";
out += &(if truthy(get(&l, "loadError")) { format!("<div class=\"mb-6 px-4 py-3 u-r-card u-bg-danger-soft u-danger text-sm\">{}</div>", t("aci_load_error")) } else { String::new() });
out += "\n  <div class=\"ui-card overflow-x-auto mb-6\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead class=\"\"><tr>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_integration"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_web"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_worker"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_last_ok"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_last_err"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_err_msg"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_breaker"));
out += "</th>\n        <th class=\"text-left is-muted\">";
out += &(t("aci_col_suspend"));
out += "</th>\n      </tr></thead>\n      <tbody>";
out += &(rows.clone());
out += "</tbody>\n    </table>\n  </div>\n  <div class=\"ui-card p-6\">\n    <h2 class=\"font-semibold u-text-1 mb-3\">";
out += &(t("aci_processes"));
out += "</h2>\n    <ul class=\"space-y-1\">";
out += &(proc_rows.clone());
out += "</ul>\n  </div>\n</div>\n";
out };
let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "integrations", "title": t("ap5_integrations_status"), "active": "integrations", "body": body}));
format!("\n{out}\n")
        }
        "admin-matches" => {

let matches = get(&l, "matches").as_array().cloned().unwrap_or_default();
let has_matches = truthy(get(&l, "matches"));
let tz_off: i64 = if get(&l, "businessTz").as_str() == Some("Asia/Dhaka") { 6 * 3_600_000 } else { 0 };
let start_fmt = |v: Option<&Value>| -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, _) = ymd_hms(ms + tz_off);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"];
    format!("{d} {} {y}, {h:02}:{min:02}", MON[(m - 1) as usize])
};
let count_status = |s: &str| if has_matches { matches.iter().filter(|m| get(m, "status").as_str() == Some(s)).count() } else { 0 };
let mut out = String::new();
out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "matches", "part": "open", "title": t("admin_title_matches"), "active": "matches", "pageHeader": {"phTitle": t("amt_title"), "phSubtitle": t("amt_sub")}}));
out += "\n  \n  \n    \n  \n\n  <main class=\"flex-1\">\n    \n    <!-- Actions -->\n    <div class=\"flex items-center justify-end gap-3 mb-6\">\n      <div class=\"flex items-center gap-3\">\n        <button data-export-matches \n                class=\"ui-btn ui-btn--primary gap-2\">\n          <i class=\"fas fa-download\"></i>\n          <span>";
out += &(te("admin_btn_export_csv"));
out += "</span>\n        </button>\n        <button data-modal-open=\"add-match-modal\" \n                class=\"ui-btn ui-btn--soft-warning gap-2 active:scale-[0.985]\">\n          <i class=\"fas fa-plus\"></i>\n          <span>";
out += &(te("admin_btn_new_match"));
out += "</span>\n        </button>\n      </div>\n    </div>\n\n    <!-- Stats Cards -->\n    <div class=\"grid grid-cols-2 md:grid-cols-4 gap-4 mb-6\">\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex items-center justify-between\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
out += &(te("admin_stat_total_matches"));
out += "</p>\n            <p class=\"text-3xl font-bold u-text-1 mt-1\">";
out += &((if has_matches { matches.len() } else { 0 }).to_string());
out += "</p>\n          </div>\n          <div class=\"w-12 h-12 u-bg-brand-soft u-r-card flex items-center justify-center\">\n            <i class=\"fas fa-tachometer-alt u-brand text-2xl\"></i>\n          </div>\n        </div>\n      </div>\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex items-center justify-between\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
out += &(te("admin_stat_live_now"));
out += "</p>\n            <p class=\"text-3xl font-bold u-danger mt-1\">";
out += &(count_status("live").to_string());
out += "</p>\n          </div>\n          <div class=\"w-12 h-12 u-bg-danger-soft u-r-card flex items-center justify-center\">\n            <i class=\"fas fa-broadcast-tower u-danger text-2xl\"></i>\n          </div>\n        </div>\n      </div>\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex items-center justify-between\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
out += &(te("admin_status_upcoming"));
out += "</p>\n            <p class=\"text-3xl font-bold u-warning mt-1\">";
out += &(count_status("upcoming").to_string());
out += "</p>\n          </div>\n          <div class=\"w-12 h-12 u-bg-warning-soft u-r-card flex items-center justify-center\">\n            <i class=\"fas fa-clock u-warning text-2xl\"></i>\n          </div>\n        </div>\n      </div>\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex items-center justify-between\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
out += &(te("admin_status_completed"));
out += "</p>\n            <p class=\"text-3xl font-bold u-success mt-1\">";
out += &(count_status("completed").to_string());
out += "</p>\n          </div>\n          <div class=\"w-12 h-12 u-bg-success-soft u-r-card flex items-center justify-center\">\n            <i class=\"fas fa-check-circle u-success text-2xl\"></i>\n          </div>\n        </div>\n      </div>\n    </div>\n\n    <!-- Search & Filters -->\n    <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 mb-6 u-on-brand\">\n      <div class=\"flex flex-col md:flex-row gap-4\">\n        <div class=\"flex-1\">\n          <div class=\"relative\">\n            <i class=\"fas fa-search absolute left-4 top-3.5 u-text-2\"></i>\n            <input type=\"text\" id=\"searchInput\" placeholder=\"";
out += &(te("admin_ph_search_team"));
out += "\" \n                   class=\"ui-input w-full\"\n                   data-match-filter>\n          </div>\n        </div>\n        <div class=\"w-full md:w-48\">\n          <select id=\"statusFilter\" data-match-filter \n                  class=\"ui-select w-full\">\n            <option value=\"\">";
out += &(te("admin_filter_all_status"));
out += "</option>\n            <option value=\"live\">";
out += &(te("admin_status_live"));
out += "</option>\n            <option value=\"upcoming\">";
out += &(te("admin_status_upcoming"));
out += "</option>\n            <option value=\"completed\">";
out += &(te("admin_status_completed"));
out += "</option>\n          </select>\n        </div>\n        <div class=\"w-full md:w-48\">\n          <select id=\"sportFilter\" data-match-filter \n                  class=\"ui-select w-full\">\n            <option value=\"\">";
out += &(te("admin_filter_all_sports"));
out += "</option>\n            <option value=\"cricket\">";
out += &(te("admin_sport_cricket"));
out += "</option>\n            <option value=\"football\">";
out += &(te("admin_sport_football"));
out += "</option>\n            <option value=\"basketball\">";
out += &(te("admin_sport_basketball"));
out += "</option>\n            <option value=\"tennis\">";
out += &(te("admin_sport_tennis"));
out += "</option>\n          </select>\n        </div>\n      </div>\n    </div>\n\n    <!-- Matches Table -->\n    <div class=\"u-bg-brand-grad u-r-card border u-border-brand overflow-x-auto u-on-brand\">\n      <table class=\"ui-table ui-table--cards\" id=\"matchesTable\">\n        <thead class=\"\">\n          <tr class=\"is-muted\">\n            <th class=\"text-left font-normal\">";
out += &(te("admin_col_match"));
out += "</th>\n            <th class=\"text-center font-normal is-center\">";
out += &(te("admin_col_sport"));
out += "</th>\n            <th class=\"text-center font-normal is-center\">";
out += &(te("admin_col_start_time"));
out += "</th>\n            <th class=\"text-center font-normal is-center\">";
out += &(te("admin_col_status"));
out += "</th>\n            <th class=\"text-center font-normal is-center\">";
out += &(te("admin_col_markets"));
out += "</th>\n            <th class=\"text-center font-normal is-center\">";
out += &(te("admin_col_actions"));
out += "</th>\n          </tr>\n        </thead>\n        <tbody class=\"divide-y u-divide is-muted\">\n          ";
if has_matches && !matches.is_empty() {
out += "\n            ";
for m in &matches {
out += "\n            <tr class=\"match-row\" \n                data-team=\"";
out += &(esc(&json!(format!("{} {}", js_str(m, "team_a"), js_str(m, "team_b")).to_lowercase())));
out += "\" \n                data-sport=\"";
out += &(esc(&json!(or(get(m, "sport"), "").to_lowercase())));
out += "\" \n                data-status=\"";
out += &(esc(get(m, "status")));
out += "\">\n              <td class=\"\">\n                <div class=\"font-semibold u-text-1\">";
out += &(esc(get(m, "team_a")));
out += " vs ";
out += &(esc(get(m, "team_b")));
out += "</div>\n                <div class=\"text-xs u-text-2\">";
out += &(esc(&json!(or(get(m, "title"), ""))));
out += "</div>\n              </td>\n              <td class=\"text-center is-center\">\n                <span class=\"px-3 py-1 text-xs rounded-full u-bg-brand-grad u-on-brand\">";
out += &(esc(&json!(or(get(m, "sport"), "N/A"))));
out += "</span>\n              </td>\n              <td class=\"text-center is-center\">\n                ";
out += &(esc(&json!(if truthy(get(m, "start_time")) { start_fmt(m.get("start_time")) } else { "Not set".into() })));
out += "\n              </td>\n              <td class=\"text-center is-center\">\n                ";
if get(m, "status").as_str() == Some("live") {
out += "\n                  <span class=\"ui-badge ui-badge--danger\">";
out += &(te("admin_badge_live"));
out += "</span>\n                ";
} else if get(m, "status").as_str() == Some("upcoming") {
out += "\n                  <span class=\"ui-badge ui-badge--warning\">";
out += &(te("admin_status_upcoming"));
out += "</span>\n                ";
} else {
out += "\n                  <span class=\"ui-badge ui-badge--success\">";
out += &(te("admin_status_completed"));
out += "</span>\n                ";
}
out += "\n              </td>\n              <td class=\"text-center is-center\">\n                <a href=\"/admin/markets/";
out += &(esc(get(m, "id")));
out += "\" \n                   class=\"ui-btn ui-btn--primary ui-btn--sm gap-1.5\">\n                  <i class=\"fas fa-chart-line\"></i>\n                  <span>";
out += &(te("admin_btn_view_markets"));
out += "</span>\n                </a>\n              </td>\n              <td class=\"\">\n                <div class=\"flex justify-center gap-2\">\n                  ";
if !matches!(get(m, "status").as_str(), Some("cancelled" | "completed" | "finished")) {
out += "\n                  <form action=\"/admin/matches/";
out += &(esc(get(m, "id")));
out += "/cancel\" method=\"POST\" data-confirm=\"";
out += &(te("admin_confirm_cancel_match"));
out += "\">\n                    <button type=\"submit\" class=\"ui-btn ui-btn--soft-warning ui-btn--sm gap-1\">\n                      <i class=\"fas fa-ban\"></i><span>";
out += &(te("admin_btn_cancel_match"));
out += "</span>\n                    </button>\n                  </form>\n                  ";
}
out += "\n                  <form action=\"/admin/matches/";
out += &(esc(get(m, "id")));
out += "/delete\" method=\"POST\" data-confirm=\"Delete this match permanently?\">\n                    <button type=\"submit\" aria-label=\"";
out += &(te("admin_ui_delete_match"));
out += "\" title=\"";
out += &(te("admin_ui_delete_match"));
out += "\"\n                            class=\"ui-btn ui-btn--soft-danger ui-btn--sm gap-1\">\n                      <i class=\"fas fa-trash\"></i>\n                    </button>\n                  </form>\n                </div>\n              </td>\n            </tr>\n            ";
}
out += "\n          ";
} else {
out += "\n            <tr>\n              <td colspan=\"6\" class=\"text-center is-center is-muted\">\n                <i class=\"fas fa-inbox text-4xl mb-3 block\"></i>\n                ";
out += &(te("admin_empty_matches"));
out += "\n              </td>\n            </tr>\n          ";
}
out += "\n        </tbody>\n      </table>\n    </div>\n\n    <!-- Add Match Modal -->\n    <div id=\"add-match-modal\" class=\"ui-modal-overlay\" data-ui-modal hidden>\n      <div class=\"ui-modal p-8\" role=\"dialog\" aria-modal=\"true\">\n        <h3 class=\"text-xl font-bold u-text-1 mb-6 flex items-center gap-2\">\n          <i class=\"fas fa-plus-circle u-warning\"></i> \n          ";
out += &(te("admin_add_new_match_heading"));
out += "\n        </h3>\n        \n        <form action=\"/admin/matches/add\" method=\"POST\">\n          <div class=\"space-y-4\">\n            <div>\n              <label class=\"text-sm u-text-2 block mb-1.5\">";
out += &(te("admin_field_team_a"));
out += "</label>\n              <input type=\"text\" name=\"team_a\" required placeholder=\"";
out += &(te("admin_ph_eg_bangladesh"));
out += "\" \n                     class=\"ui-input w-full\">\n            </div>\n            <div>\n              <label class=\"text-sm u-text-2 block mb-1.5\">";
out += &(te("admin_field_team_b"));
out += "</label>\n              <input type=\"text\" name=\"team_b\" required placeholder=\"";
out += &(te("admin_ph_eg_india"));
out += "\" \n                     class=\"ui-input w-full\">\n            </div>\n            <div class=\"grid grid-cols-2 gap-4\">\n              <div>\n                <label class=\"text-sm u-text-2 block mb-1.5\">";
out += &(te("admin_col_sport"));
out += "</label>\n                <select name=\"sport\" class=\"ui-select w-full\">\n                  <option value=\"cricket\">";
out += &(te("admin_sport_cricket"));
out += "</option>\n                  <option value=\"football\">";
out += &(te("admin_sport_football"));
out += "</option>\n                  <option value=\"basketball\">";
out += &(te("admin_sport_basketball"));
out += "</option>\n                  <option value=\"tennis\">";
out += &(te("admin_sport_tennis"));
out += "</option>\n                </select>\n              </div>\n              <div>\n                <label class=\"text-sm u-text-2 block mb-1.5\">";
out += &(te("admin_col_start_time"));
out += "</label>\n                <input type=\"datetime-local\" name=\"start_time\" \n                       class=\"ui-input w-full\">\n                <p class=\"text-xs u-text-2 mt-1.5\">";
out += &(te("admin_start_time_hint"));
out += "</p>\n              </div>\n            </div>\n          </div>\n\n          <div class=\"flex gap-3 mt-8\">\n            <button type=\"button\" data-modal-close=\"add-match-modal\"\n                    class=\"ui-btn ui-btn--primary flex-1\">";
out += &(te("admin_btn_cancel"));
out += "</button>\n            <button type=\"submit\" \n                    class=\"ui-btn ui-btn--soft-warning flex-1 active:scale-[0.985]\">";
out += &(te("admin_btn_add_match"));
out += "</button>\n          </div>\n        </form>\n      </div>\n    </div>\n\n<script src=\"/js/admin-matches.js\"></script>\n  </main>\n  \n";
out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
out += "\n";
out
        }
        "admin-system-settings" => {

let s = get(&l, "settings");
let field = |name: &str, label: &str, typ: &str, value: &Value, step: Option<&str>, placeholder: Option<&str>| -> String {
    let attrs = format!("{}{}",
        step.map_or(String::new(), |v| format!(" step=\"{v}\"")),
        placeholder.map_or(String::new(), |v| format!(" placeholder=\"{}\"", esc_html_q(&json!(v)))));
    format!("<div><label class=\"block text-sm font-medium mb-1.5 u-text-1\">{label}</label><input type=\"{typ}\" name=\"{name}\" value=\"{}\"{attrs} class=\"ui-input w-full\"></div>",
        if value.is_null() { String::new() } else { esc_html_q(value) })
};
let toggle = |name: &str, label: &str, checked: bool, hint: Option<String>| -> String {
    format!("<label class=\"flex items-center gap-3 py-2\"><input type=\"hidden\" name=\"{name}\" value=\"false\"><input type=\"checkbox\" name=\"{name}\" value=\"true\" {} class=\"w-5 h-5\"><span class=\"text-sm font-medium u-text-1\">{label}{}</span></label>",
        if checked { "checked" } else { "" },
        hint.map_or(String::new(), |h| format!("<span class=\"block text-xs u-text-2 font-normal\">{h}</span>")))
};
let tab_panel = |id: &str, title: &str, icon: &str, content: String| -> String {
    format!("<div id=\"tab-{id}\" class=\"ui-card settings-tab hidden p-6\"><h2 class=\"font-semibold u-text-1 mb-4\"><i class=\"fas {icon} u-brand\"></i> {title}</h2><div class=\"grid grid-cols-1 sm:grid-cols-2 gap-5\">{content}</div></div>")
};
let tabs: Vec<(&str, String, &str)> = vec![
    ("general", t("ap5_general"), "fa-gear"),
    ("site", t("ap5_site_info"), "fa-globe"),
    ("smtp", "SMTP".into(), "fa-envelope"),
    ("sms", "SMS".into(), "fa-comment-sms"),
    ("payment", t("ap5_payment_gateway"), "fa-credit-card"),
    ("security", t("ap5_security"), "fa-shield-halved"),
    ("api", "API".into(), "fa-plug"),
    ("upload", t("ap5_upload_limits"), "fa-upload"),
    ("session", t("ap5_session"), "fa-clock"),
    ("maintenance", t("ap5_maintenance"), "fa-screwdriver-wrench"),
    ("localization", t("ap5_localization"), "fa-language"),
];
let tab_buttons: String = tabs.iter().enumerate().map(|(i, (id, label, icon))| {
    format!("<button type=\"button\" data-show-tab=\"{}\" data-tab=\"{id}\" class=\"tab-btn px-4 py-2.5 u-r-card text-sm font-medium whitespace-nowrap {}\"><i class=\"fas {icon}\"></i> {label}</button>",
        esc_html_q(&json!(id)),
        if i == 0 { "u-bg-elevated u-text-1" } else { "u-bg-card border u-text-2" })
}).collect();
let f = |name: &str, label_key: &str, typ: &str| field(name, &t(label_key), typ, get(s, name), None, None);

let body = { let mut out = String::new();
out += "\n<div class=\"max-w-6xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
out += &(t("asy_subtitle"));
out += "</p>\n        </div>\n        <span class=\"px-4 py-2 u-r-card text-sm font-semibold ";
out += &(if truthy(get(&l, "redisConnected")) { "u-bg-success-soft u-success".to_string() } else { "u-bg-warning-soft u-warning".to_string() });
out += "\">\n            <i class=\"fas fa-bolt\"></i> ";
out += &(t("ap5_redis"));
out += " ";
out += &(if truthy(get(&l, "redisConnected")) { "Connected".to_string() } else { "Fallback (DB direct)".to_string() });
out += "\n        </span>\n    </div>\n\n    ";
out += &(if truthy(get(&l, "saved")) { format!("<div class=\"mb-4 px-4 py-3 u-bg-success-soft u-success u-r-card text-sm font-medium\">✅ {}</div>", t("asy_saved")) } else { String::new() });
out += "\n\n    <div class=\"flex gap-2 mb-6 overflow-x-auto pb-2\">";
out += &(tab_buttons.clone());
out += "</div>\n\n    <form method=\"POST\" action=\"/admin/settings/update\" class=\"space-y-4\">\n        <input type=\"hidden\" name=\"redirect_to\" value=\"system-settings\">\n\n        ";
out += &(tab_panel("general", &t("ap5_general_settings"), "fa-gear", f("site_name", "ap5_site_name", "text")+&f("support_email", "ap5_support_email", "email")+&f("support_phone", "ap5_support_phone", "text")+&f("max_login_attempts", "ap5_max_login_attempts", "number")));
out += "\n\n        ";
out += &(tab_panel("site", &t("ap5_site_information"), "fa-globe", f("site_tagline", "ap5_tagline", "text")+&f("min_deposit", "ap5_min_deposit", "number")+&f("max_deposit", "adms_max_deposit", "number")+&f("min_withdraw", "ap5_min_withdraw", "number")+&f("min_bet", "ap5_min_bet", "number")+&f("max_bet", "ap5_max_bet", "number")+&field("max_win", &t("adms_max_win"), "number", &json!(if truthy(get(s, "max_win")) { get(s, "max_win").clone() } else { json!(1000000) }), None, None)+&f("max_daily_bets", "ap5_max_daily_bets", "number")));
out += "\n\n        ";
out += &(tab_panel("smtp", &t("ap5_smtp_settings"), "fa-envelope", field("smtp_host", &t("ap5_smtp_host"), "text", get(s, "smtp_host"), None, Some("smtp.gmail.com"))+&field("smtp_port", &t("ap5_smtp_port"), "number", get(s, "smtp_port"), None, Some("587"))+&field("smtp_from_name", &t("ap5_from_name"), "text", get(s, "smtp_from_name"), None, Some("BET420"))+&f("smtp_from_email", "ap5_from_email", "email")+&format!("<div class=\"sm:col-span-2\">{}</div>", toggle("smtp_secure", &t("ap5_use_tls_ssl"), truthy(get(s, "smtp_secure")), None))+&format!("<p class=\"sm:col-span-2 text-xs u-text-2\">{}</p>", t("asy_smtp_note"))));
out += "\n\n        ";
out += &(tab_panel("sms", &t("ap5_sms_settings"), "fa-comment-sms", field("sms_provider", &t("ap5_sms_provider"), "text", get(s, "sms_provider"), None, Some("e.g. Twilio, BulkSMSBD"))+&f("sms_sender_id", "ap5_sender_id", "text")+&format!("<p class=\"sm:col-span-2 text-xs u-text-2\">{}</p>", t("asy_sms_note"))));
out += "\n\n        ";
out += &(tab_panel("payment", &t("ap5_payment_gateway"), "fa-credit-card", toggle("payment_deposit_enabled", &t("ap5_deposits_enabled"), truthy(get(s, "payment_deposit_enabled")), Some(t("asy_dep_hint")))+&toggle("payment_withdraw_enabled", &t("ap5_withdrawals_enabled"), truthy(get(s, "payment_withdraw_enabled")), Some(t("asy_wd_hint")))+&toggle("payment_gateway_live_mode", &t("asy_live_mode"), truthy(get(s, "payment_gateway_live_mode")), Some(t("asy_live_hint")))+&field("deposit_commission_percent", &t("ap5_deposit_commission"), "number", get(s, "deposit_commission_percent"), Some("0.01"), None)+&field("withdraw_commission_percent", &t("ap5_withdraw_commission"), "number", get(s, "withdraw_commission_percent"), Some("0.01"), None)+&format!("<p class=\"sm:col-span-2 text-xs u-text-2\">{}</p>", t("asy_sslcz_note"))));
out += "\n\n        ";
out += &(tab_panel("security", &t("ap5_security_settings"), "fa-shield-halved", f("max_login_attempts", "ap5_max_login_attempts", "number")+&format!("<div><a href=\"/admin/feature-flags\" class=\"ui-btn ui-btn--soft-danger\">{}</a></div>", t("asy_2fa_link"))));
out += "\n\n        ";
out += &(tab_panel("api", &t("ap5_api_settings"), "fa-plug", toggle("api_public_enabled", &t("ap5_public_api_enabled"), truthy(get(s, "api_public_enabled")), None)+&field("api_rate_limit_per_15min", &t("ap5_rate_limit_per_15_min"), "number", get(s, "api_rate_limit_per_15min"), None, Some("300"))));
out += "\n\n        ";
out += &(tab_panel("upload", &t("ap5_upload_limits"), "fa-upload", field("upload_max_size_mb", &t("ap5_max_upload_size_mb"), "number", get(s, "upload_max_size_mb"), None, Some("5"))+&field("upload_allowed_types", &t("ap5_allowed_file_types"), "text", get(s, "upload_allowed_types"), None, Some("jpg,png,pdf"))));
out += "\n\n        ";
out += &(tab_panel("session", &t("ap5_session_settings"), "fa-clock", field("session_idle_timeout_minutes", &t("asy_idle_timeout"), "number", get(s, "session_idle_timeout_minutes"), None, Some("0"))+&format!("<p class=\"sm:col-span-2 text-xs u-text-2\">{}</p>", t("asy_session_note"))));
out += "\n\n        ";
out += &(tab_panel("maintenance", &t("ap5_maintenance_settings"), "fa-screwdriver-wrench", toggle("maintenance_mode", &t("ap5_maintenance_mode"), truthy(get(s, "maintenance_mode")), Some(t("asy_maint_hint")))+&f("maintenance_eta", "asy_eta", "text")+&format!("<div class=\"sm:col-span-2\">{}</div>", f("maintenance_message", "ap5_maintenance_message", "text"))+&format!("<div class=\"sm:col-span-2\">{}</div>", f("maintenance_allowed_ips", "ap5_allowed_ips_comma_separated", "text"))));
out += "\n\n        ";
out += &(tab_panel("localization", &t("ap5_localization_settings"), "fa-language", field("default_language", &t("ap5_default_language"), "text", get(s, "default_language"), None, Some("bn"))+&field("default_timezone", &t("ap5_default_timezone"), "text", get(s, "default_timezone"), None, Some("Asia/Dhaka"))+&field("default_currency", &t("ap5_default_currency"), "text", get(s, "default_currency"), None, Some("BDT"))));
out += "\n\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
out += &(t("ap5_save_all_changes"));
out += "</button>\n    </form>\n</div>\n\n<script src=\"/js/views/admin-system-settings.js\"></script>\n";
out };
let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "system-settings", "title": t("ap5_system_settings"), "active": "system-settings", "body": body}));
format!("\n{out}\n")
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

fn ui_call(op: &str, args: Value) -> Value { crate::admin_ui::call(&json!({"op": op, "args": args})) }

fn ui_str(op: &str, args: Value) -> String { text(&ui_call(op, args)) }

fn status_badge(s: &Value, label: &str) -> String { ui_str("statusBadge", json!([s, label])) }

fn iso_time(v: &Value) -> String {
    let Some(ms) = date_ms(Some(v)) else { return String::new() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{sec:02}.{:03}Z", ms.rem_euclid(1000))
}

fn us_date(v: Option<&Value>, second: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {d}, {y}, {h12}:{min:02}{} {}", MON[(m - 1) as usize],
        if second { format!(":{sec:02}") } else { String::new() }, if h < 12 { "AM" } else { "PM" })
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

fn encode_uri(s: &str) -> String { s.bytes().map(|b| match b { b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'-'|b'_'|b'.'|b'~'|b'!'|b'*'|b'\''|b'('|b')' => (b as char).to_string(), _ => format!("%{b:02X}") }).collect() }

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

fn gb_datetime(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}")
}

fn string_of(v: Option<&Value>) -> String {
    match v { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(x) => text(x) }
}

fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}

fn admin_layout(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    super::super::render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}

fn esc_html_q(v: &Value) -> String {
    if v.is_null() { return String::new(); }
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}


#[cfg(test)]
mod tests {
    use super::*;

    fn r(name: &str, locals: Value) -> String { super::super::super::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }

    #[test]
    fn parity_night3_admin() {
        let out = r("admin-backups", json!({"encryptionEnabled": true, "filterType": "database",
            "backups": [{"id": 3, "type": "database", "filename": "b<x>.sql", "size_bytes": "5242880",
                "encrypted": true, "compressed": true, "source": "manual", "status": "completed",
                "created_at": "2026-01-02T15:04:05.000Z"}]}));
        assert!(out.starts_with("\n<!DOCTYPE html>"), "{out}");
        assert!(out.contains("/admin/backups/3/download") && out.contains("b&lt;x&gt;.sql")
            && out.contains("5.0 MB") && out.contains("Jan 2, 2026, 3:04 PM"), "{out}");
        let out = r("admin-cron-jobs", json!({"success": ["hi<x>"],
            "jobs": [{"key": "k1", "label": "Job<x>", "description": "d", "enabled": true, "isDead": false,
                "last_status": "error", "interval_ms": 3600000, "max_retries": 3,
                "last_run_at": "2026-01-02T03:04:05.000Z", "last_attempts": 2, "last_message": "boom"}],
            "recentLogs": [{"job_key": "k1", "status": "success", "attempts": 1, "duration_ms": 42,
                "triggered_by": "cron", "message": "ok", "started_at": "2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("Job&lt;x&gt;") && out.contains("hi&lt;x&gt;")
            && out.contains("/admin/cron-jobs/k1/run") && out.contains("২/১/২০২৬, ৩:০৪:০৫ AM"), "{out}");
        let out = r("admin-duplicate-accounts", json!({"total": 1, "page": 2, "totalPages": 3,
            "filters": {"status": "open", "min_score": "70", "user_id": "7"},
            "logs": [{"id": 9, "user_id": 7, "username": "u<x>", "risk_score": 85,
                "match_types": ["shared_device", "shared_ip"], "matched_user_ids": [8],
                "reason": "r<x>", "status": "open", "created_at": "2026-01-02T15:04:05.000Z"}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("85 / 100")
            && out.contains("/admin/duplicate-accounts/9/review")
            && out.contains("page=1&status=open&min_score=70&user_id=7"), "{out}");
        let out = r("admin-fraud-logs", json!({"total": 1, "page": 1, "totalPages": 1,
            "filters": {"risk_level": "high"},
            "logs": [{"id": 4, "user_id": 7, "username": "u<x>", "risk_level": "high",
                "reason": "bad<x>", "status": "open", "created_at": "2026-01-02T15:04:05.000Z"}]}));
        assert!(out.contains("HIGH") && out.contains("bad&lt;x&gt;")
            && out.contains("/admin/fraud-logs/4/review"), "{out}");
        let out = r("admin-integrations", json!({"canManage": true, "csrfToken": "tok",
            "report": {"integrations": [{"id": "sms<x>", "label": "SMS<x>", "group": "messaging",
                "configured": {"web": true, "worker": null},
                "lastSuccessAt": "2026-01-02T03:04:05.000Z", "lastError": "e<x>",
                "breaker": {"web": {"state": "open"}, "worker": null},
                "authError": {"active": true, "status": 401, "lastAt": "2026-01-02T03:04:05.000Z", "count": 2},
                "suspend": {"suspendable": true, "suspended": false, "suspendCount": 1}}],
                "processes": [{"role": "web", "online": true,
                    "bootedAt": "2026-01-02T03:04:05.000Z", "lastSeen": "2026-01-02T03:04:05.000Z"}]}}));
        assert!(out.contains("SMS&lt;x&gt;") && out.contains("2026-01-02 03:04:05 UTC")
            && out.contains("aci_breaker_open") && out.contains("/admin/integrations/sms%3Cx%3E/suspend")
            && out.contains("value=\"tok\""), "{out}");
        let out = r("admin-matches", json!({"businessTz": "Asia/Dhaka",
            "matches": [{"id": 5, "team_a": "A<x>", "team_b": "B", "title": "T", "sport": "Football",
                "status": "live", "start_time": "2026-09-02T03:04:05.000Z"}]}));
        assert!(out.contains("A&lt;x&gt; vs B") && out.contains("2 Sept 2026, 09:04")
            && out.contains("/admin/markets/5") && out.contains("data-team=\"a&lt;x&gt; b\""), "{out}");
        let out = r("admin-system-settings", json!({"redisConnected": true, "saved": true,
            "settings": {"site_name": "Bet<x>", "smtp_secure": true, "max_win": 0,
                "payment_deposit_enabled": true}}));
        assert!(out.contains("value=\"Bet&lt;x&gt;\"") && out.contains("value=\"1000000\"")
            && out.contains("data-show-tab=\"general\"") && out.contains("Connected")
            && out.contains("name=\"smtp_secure\" value=\"true\" checked"), "{out}");
        for p in ["admin/backups", "admin/cron-jobs", "admin/duplicate-accounts", "admin/fraud-logs", "admin/integrations", "admin/matches", "admin/system-settings"] {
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
        "admin-agent-detail" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut base = Value::Null;
            let mut v = Value::Null;
            let mut out = String::new();
            v = { let a = get(&l, "view").clone(); if truthy(&a) { a } else { json!("users") } };
            base = json!(format!("/admin/agents/{}", text(get(get(&l, "agent"), "id"))));
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"pageId": json!("agents"), "part": json!("open"), "desktop": json!(true), "title": json!(t("agent_admin_title")), "active": json!("agents"), "pageHeader": json!({"phTitle": jget(get(&l, "agent").clone(), "username"), "phSubtitle": json!(t("agent_admin_sub"))})}))));
            out += "\n\n  <div class=\"u-grid u-grid--kpi u-mb-3 adm-agkpi\">\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &esc(&json!(t("agent_col_balance")));
            out += "</div><div class=\"ui-kpi__value\">";
            out += &esc(&json!(format!("৳{}", money2(&jget(get(&l, "agent").clone(), "balance")))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &esc(&json!(t("agent_total_from_admin")));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &esc(&json!(format!("৳{}", money2(&jget(get(&l, "totals").clone(), "fromAdmin")))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &esc(&json!(t("agent_total_to_admin")));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &esc(&json!(format!("৳{}", money2(&jget(get(&l, "totals").clone(), "toAdmin")))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &esc(&json!(t("agent_col_status")));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            if truthy(&jget(get(&l, "agent").clone(), "is_blocked")) {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &esc(&json!(t("agent_status_blocked")));
            out += "</span>";
            } else {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &esc(&json!(t("agent_status_active")));
            out += "</span>";
            }
            out += "</div></div>\n  </div>\n\n  ";
            out += &text(&json!(inc(root, &l, lang, stamp, "agent-subnav", json!({"navActive": v.clone(), "navItems": Value::Array(vec![json!({"v": json!("back"), "href": json!("/admin/agents"), "icon": json!("fa-arrow-left"), "label": json!(t("agent_list_heading"))}), json!({"v": json!("users"), "href": base.clone(), "icon": json!("fa-users"), "label": jadd(jadd(jadd(json!(t("agent_users_heading")), json!(" (")), json!(jlen(&get(&l, "users").clone()) as i64)), json!(")"))}), json!({"v": json!("balance"), "href": jadd(base.clone(), json!("?view=balance")), "icon": json!("fa-wallet"), "label": json!(t("agent_col_balance"))}), json!({"v": json!("statement"), "href": jadd(base.clone(), json!("?view=statement")), "icon": json!("fa-receipt"), "label": json!(t("agent_nav_statement"))}), json!({"v": json!("settings"), "href": jadd(base.clone(), json!("?view=settings")), "icon": json!("fa-gear"), "label": json!(t("agent_nav_settings"))})])}))));
            out += "\n\n";
            if truthy(&json!(strict_eq(Some(&v.clone()), Some(&json!("balance"))))) {
            out += "\n  <div class=\"u-grid u-grid--main-side u-mb-4\">\n    <div class=\"ui-card ui-card--pad\">\n      <div class=\"ui-card__head\"><span><i class=\"fas fa-plus\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_credit_heading")));
            out += "</span></div>\n      <form method=\"POST\" action=\"/admin/agents/";
            out += &esc(&jget(get(&l, "agent").clone(), "id"));
            out += "/credit\" class=\"ag-quick-credit\">\n        <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" required inputmode=\"numeric\" placeholder=\"";
            out += &esc(&json!(t("agent_col_amount")));
            out += "\" aria-label=\"";
            out += &esc(&json!(t("agent_col_amount")));
            out += "\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--success\">";
            out += &esc(&json!(t("agent_credit_btn")));
            out += "</button>\n      </form>\n    </div>\n    <div class=\"ui-card ui-card--pad\">\n      <div class=\"ui-card__head\"><span><i class=\"fas fa-minus\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_debit_heading")));
            out += "</span></div>\n      <form method=\"POST\" action=\"/admin/agents/";
            out += &esc(&jget(get(&l, "agent").clone(), "id"));
            out += "/debit\" class=\"u-stack u-stack--sm\" data-confirm=\"";
            out += &esc(&json!(t("agent_debit_confirm")));
            out += "\" data-confirm-danger>\n        <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" required placeholder=\"";
            out += &esc(&json!(t("agent_col_amount")));
            out += "\" aria-label=\"";
            out += &esc(&json!(t("agent_col_amount")));
            out += "\">\n        <input class=\"ui-input\" type=\"text\" name=\"note\" maxlength=\"200\" placeholder=\"";
            out += &esc(&json!(t("agent_col_note")));
            out += "\" aria-label=\"";
            out += &esc(&json!(t("agent_col_note")));
            out += "\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--block\">";
            out += &esc(&json!(t("agent_debit_btn")));
            out += "</button>\n      </form>\n    </div>\n  </div>\n\n";
            } else if truthy(&json!(strict_eq(Some(&v.clone()), Some(&json!("statement"))))) {
            out += "\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\"><span>";
            out += &esc(&json!(t("agent_ledger_heading")));
            out += "</span></div>\n    ";
            out += &text(&json!(inc(root, &l, lang, stamp, "agent-statement", json!({"ledger": get(&l, "ledger").clone(), "agentName": jget(get(&l, "agent").clone(), "username")}))));
            out += "\n  </div>\n\n";
            } else if truthy(&json!(strict_eq(Some(&v.clone()), Some(&json!("settings"))))) {
            out += "\n  <div class=\"ui-card ui-card--pad u-mb-4\">\n    <div class=\"ui-card__head\"><span><i class=\"fas fa-link\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_col_link")));
            out += "</span></div>\n    <p class=\"u-mono u-break\">";
            out += &esc(&jget(get(&l, "agent").clone(), "link"));
            out += "</p>\n    <p class=\"u-small\">";
            out += &esc(&json!(t("agent_link_hint")));
            out += "</p>\n    <div class=\"ui-card__head u-mt-5\"><span><i class=\"fas fa-users\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_user_link")));
            out += "</span></div>\n    <p class=\"u-mono u-break\">";
            out += &esc(&jget(get(&l, "agent").clone(), "userLink"));
            out += "</p>\n  </div>\n\n  <div class=\"u-grid u-grid--main-side u-mb-4\">\n    <div class=\"ui-card ui-card--pad\">\n      <div class=\"ui-card__head\"><span><i class=\"fas fa-key\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_password_heading")));
            out += "</span></div>\n      <form method=\"POST\" action=\"/admin/agents/";
            out += &esc(&jget(get(&l, "agent").clone(), "id"));
            out += "/password\" class=\"u-stack u-stack--sm\" autocomplete=\"off\">\n        <input class=\"ui-input\" type=\"password\" name=\"password\" required minlength=\"14\" autocomplete=\"new-password\" placeholder=\"";
            out += &esc(&json!(t("agent_col_password")));
            out += "\" aria-label=\"";
            out += &esc(&json!(t("agent_col_password")));
            out += "\">\n        <input class=\"ui-input\" type=\"password\" name=\"confirmPassword\" required minlength=\"14\" autocomplete=\"new-password\" placeholder=\"";
            out += &esc(&json!(t("agent_col_password_confirm")));
            out += "\" aria-label=\"";
            out += &esc(&json!(t("agent_col_password_confirm")));
            out += "\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\">";
            out += &esc(&json!(t("agent_password_btn")));
            out += "</button>\n      </form>\n    </div>\n    <div class=\"ui-card ui-card--pad\">\n      <div class=\"ui-card__head\"><span><i class=\"fas fa-shield-halved\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_2fa_reset_heading")));
            out += "</span></div>\n      <p class=\"u-small\">";
            out += &esc(&json!(t("agent_2fa_reset_hint")));
            out += "</p>\n      <form method=\"POST\" action=\"/admin/agents/";
            out += &esc(&jget(get(&l, "agent").clone(), "id"));
            out += "/2fa/reset\" data-confirm=\"";
            out += &esc(&json!(t("agent_2fa_reset_confirm")));
            out += "\" data-confirm-danger>\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\">";
            out += &esc(&json!(t("agent_2fa_reset_btn")));
            out += "</button>\n      </form>\n    </div>\n    <div class=\"ui-card ui-card--pad\">\n      <div class=\"ui-card__head\"><span><i class=\"fas fa-ban\" aria-hidden=\"true\"></i> ";
            out += &esc(&json!(t("agent_block_heading")));
            out += "</span></div>\n      <p class=\"u-small\">";
            out += &esc(&json!(t("agent_block_hint")));
            out += "</p>\n      <form method=\"POST\" action=\"/admin/agents/";
            out += &esc(&jget(get(&l, "agent").clone(), "id"));
            out += "/block\" data-confirm=\"";
            out += &esc(&(if truthy(&jget(get(&l, "agent").clone(), "is_blocked")) { json!(t("agent_unblock_confirm")) } else { json!(t("agent_block_confirm")) }));
            out += "\"";
            if truthy(&json!(!truthy(&jget(get(&l, "agent").clone(), "is_blocked")))) {
            out += " data-confirm-danger";
            }
            out += ">\n        <input type=\"hidden\" name=\"blocked\" value=\"";
            out += &esc(&(if truthy(&jget(get(&l, "agent").clone(), "is_blocked")) { json!("0") } else { json!("1") }));
            out += "\">\n        ";
            if truthy(&jget(get(&l, "agent").clone(), "is_blocked")) {
            out += "\n          <button type=\"submit\" class=\"ui-btn ui-btn--success ui-btn--block\">";
            out += &esc(&json!(t("agent_unblock_btn")));
            out += "</button>\n        ";
            } else {
            out += "\n          <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--block\">";
            out += &esc(&json!(t("agent_block_btn")));
            out += "</button>\n        ";
            }
            out += "\n      </form>\n    </div>\n  </div>\n\n";
            } else {
            out += "\n  <div class=\"ui-card u-mb-4\">\n    <div class=\"ui-card__head\"><span>";
            out += &esc(&json!(t("agent_users_heading")));
            out += " (";
            out += &esc(&json!(jlen(&get(&l, "users").clone()) as i64));
            out += ")</span></div>\n    <div class=\"ui-table-scroll\">\n      <table class=\"ui-table adm-agtable\">\n        <thead><tr><th>";
            out += &esc(&json!(t("agent_col_user_id")));
            out += "</th><th>";
            out += &esc(&json!(t("agent_col_username")));
            out += "</th><th>";
            out += &esc(&json!(t("agent_col_balance")));
            out += "</th><th>";
            out += &esc(&json!(t("agent_col_given")));
            out += "</th><th>";
            out += &esc(&json!(t("agent_col_taken")));
            out += "</th><th>";
            out += &esc(&json!(t("agent_col_status")));
            out += "</th><th></th></tr></thead>\n        <tbody>\n          ";
            if truthy(&json!(jlen(&get(&l, "users").clone()) as i64)) {
            for u in jarr(get(&l, "users").clone()) { let u = &u;
            out += "\n            <tr>\n              <td class=\"u-mono\">#";
            out += &esc(&jget((*u).clone(), "id"));
            out += "</td>\n              <td class=\"u-strong\">";
            out += &esc(&jget((*u).clone(), "username"));
            out += "</td>\n              <td class=\"u-num\">";
            out += &esc(&json!(format!("৳{}", money2(&jget((*u).clone(), "coins")))));
            out += "</td>\n              <td class=\"u-num\">";
            out += &esc(&json!(format!("৳{}", money2(&jget((*u).clone(), "given")))));
            out += "</td>\n              <td class=\"u-num\">";
            out += &esc(&json!(format!("৳{}", money2(&jget((*u).clone(), "taken")))));
            out += "</td>\n              <td>";
            if truthy(&jget((*u).clone(), "is_banned")) {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &esc(&json!(t("agent_status_blocked")));
            out += "</span>";
            } else {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &esc(&json!(t("agent_status_active")));
            out += "</span>";
            }
            out += "</td>\n              <td><a class=\"ui-btn ui-btn--sm ui-btn--soft-brand\" href=\"/admin/users/";
            out += &esc(&jget((*u).clone(), "id"));
            out += "\">";
            out += &esc(&json!(t("agent_open_btn")));
            out += "</a></td>\n            </tr>\n          ";
            }
            } else {
            out += "\n            <tr><td colspan=\"7\"><div class=\"ui-empty\">";
            out += &esc(&json!(t("agent_users_empty")));
            out += "</div></td></tr>\n          ";
            }
            out += "\n        </tbody>\n      </table>\n    </div>\n  </div>\n\n";
            }
            out += "\n\n";
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}))));
            out += "\n";
            out
        }
        "admin-analytics" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"pageId": json!("analytics"), "part": json!("open"), "title": json!(t("admin_title_analytics")), "active": json!("analytics"), "pageHeader": json!({"phTitle": json!("Analytics Dashboard"), "phSubtitle": json!(t("aal_sub"))})}))));
            out += "\n<script src=\"/js/vendor/chart.umd.min.js\"></script>\n  \n    \n    \n      \n      \n\n      <div class=\"toolbar\">\n        <form class=\"dz28-1\" method=\"GET\" action=\"/admin/analytics\">\n          <input class=\"ui-input\" type=\"date\" name=\"from\" value=\"";
            out += &esc(&({ let a = jget(get(&l, "query").clone(), "from"); if truthy(&a) { a } else { json!("") } }));
            out += "\">\n          <input class=\"ui-input\" type=\"date\" name=\"to\" value=\"";
            out += &esc(&({ let a = jget(get(&l, "query").clone(), "to"); if truthy(&a) { a } else { json!("") } }));
            out += "\">\n          <button class=\"ui-btn--sm dz28-2\">";
            out += &esc(&json!(t("admin_btn_filter")));
            out += "</button>\n        </form>\n        <a href=\"/admin/analytics/export";
            out += &esc(&(if truthy(&jget(get(&l, "query").clone(), "from")) { jadd(jadd(jadd(json!("?from="), jget(get(&l, "query").clone(), "from")), json!("&to=")), ({ let a = jget(get(&l, "query").clone(), "to"); if truthy(&a) { a } else { json!("") } })) } else { json!("") }));
            out += "\" class=\"ui-btn--sm dz28-3\"><i class=\"fas fa-download\"></i> ";
            out += &esc(&json!(t("admin_btn_export_csv")));
            out += "</a>\n        <label class=\"dz28-4\">\n          <input type=\"checkbox\" id=\"autoRefreshToggle\" checked> ";
            out += &esc(&json!(t("admin_auto_refresh_30s")));
            out += "\n        </label>\n        <span class=\"dz28-5\" id=\"lastUpdated\"></span>\n      </div>\n\n      ";
            if truthy(&json!(!truthy(&get(&l, "data").clone()))) {
            out += "\n        <div class=\"dz28-6\">";
            out += &esc(&json!(t("admin_analytics_load_failed")));
            out += "</div>\n      ";
            } else {
            out += "\n\n      <div class=\"grid gap-3\" id=\"realtimeGrid\">\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_active_users_15m")));
            out += "</div><div class=\"val\">";
            out += &esc(&jget(jget(get(&l, "data").clone(), "realtime"), "active_now"));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_total_users")));
            out += "</div><div class=\"val\">";
            out += &esc(&jget(jget(get(&l, "data").clone(), "realtime"), "total_users"));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_bets_last_hour")));
            out += "</div><div class=\"val\">";
            out += &esc(&jget(jget(get(&l, "data").clone(), "realtime"), "bets_last_hour"));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_deposit_last_hour")));
            out += "</div><div class=\"val\">৳";
            out += &esc(&json!(locale_num(Some(&jget(jget(get(&l, "data").clone(), "realtime"), "deposit_last_hour")), true)));
            out += "</div></div>\n      </div>\n\n      <div class=\"grid gap-3\">\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_total_deposit")));
            out += "</div><div class=\"val\">৳";
            out += &esc(&json!(locale_num(Some(&jget(jget(get(&l, "data").clone(), "depositWithdraw"), "total_deposit")), true)));
            out += "</div><div class=\"sub\">";
            out += &esc(&json!(js_replace(&text(&json!(t("adm_txn_count"))), "{n}", &text(&jget(jget(get(&l, "data").clone(), "depositWithdraw"), "deposit_count")))));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_total_withdraw")));
            out += "</div><div class=\"val\">৳";
            out += &esc(&json!(locale_num(Some(&jget(jget(get(&l, "data").clone(), "depositWithdraw"), "total_withdraw")), true)));
            out += "</div><div class=\"sub\">";
            out += &esc(&json!(js_replace(&text(&json!(t("adm_txn_count"))), "{n}", &text(&jget(jget(get(&l, "data").clone(), "depositWithdraw"), "withdraw_count")))));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_pending_payments")));
            out += "</div><div class=\"val\">";
            out += &esc(&jget(jget(get(&l, "data").clone(), "depositWithdraw"), "pending_count"));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_total_staked")));
            out += "</div><div class=\"val\">৳";
            out += &esc(&json!(locale_num(Some(&jget(jget(get(&l, "data").clone(), "betStats"), "total_staked")), true)));
            out += "</div><div class=\"sub\">";
            out += &esc(&json!(js_replace(&text(&json!(t("adm_bets_count"))), "{n}", &text(&jget(jget(get(&l, "data").clone(), "betStats"), "total_bets")))));
            out += "</div></div>\n      </div>\n\n      <div class=\"grid gap-3\">\n        <div class=\"card\">\n          <div class=\"label\">";
            out += &esc(&json!(t("admin_col_queue")));
            out += "</div>\n          <span class=\"status-pill status-";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "queue"), "status") } else { json!("warning") }));
            out += "\"><i class=\"fas fa-circle dz28-7\"></i> ";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "queue"), "status") } else { json!("unknown") }));
            out += "</span>\n        </div>\n        <div class=\"card\">\n          <div class=\"label\">Redis</div>\n          <span class=\"status-pill status-";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "redis"), "status") } else { json!("warning") }));
            out += "\"><i class=\"fas fa-circle dz28-7\"></i> ";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "redis"), "status") } else { json!("unknown") }));
            out += "</span>\n        </div>\n        <div class=\"card\">\n          <div class=\"label\">";
            out += &esc(&json!(t("ap5_database")));
            out += "</div>\n          <span class=\"status-pill status-";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "database"), "status") } else { json!("error") }));
            out += "\"><i class=\"fas fa-circle dz28-7\"></i> ";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "database"), "status") } else { json!("unknown") }));
            out += "</span>\n        </div>\n        <div class=\"card\">\n          <div class=\"label\">";
            out += &esc(&json!(t("admin_stat_server_uptime")));
            out += "</div>\n          <div class=\"val sp13-1\">";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "health")) { jget(jget(jget(jget(get(&l, "data").clone(), "health"), "checks"), "uptime"), "message") } else { json!("-") }));
            out += "</div>\n        </div>\n      </div>\n\n      <div class=\"grid gap-3\">\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_api_requests")));
            out += "</div><div class=\"val\">";
            out += &esc(&jget(jget(get(&l, "data").clone(), "apiUsage"), "total_requests"));
            out += "</div><div class=\"sub\">";
            out += &esc(&json!(js_replace(&text(&json!(t("adm_errors_count"))), "{n}", &text(&jget(jget(get(&l, "data").clone(), "apiUsage"), "error_requests")))));
            out += "</div></div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_avg_response")));
            out += "</div><div class=\"val\">";
            out += &esc(&json!(js_num_value((js_num(Some(&jget(jget(get(&l, "data").clone(), "apiUsage"), "avg_response_ms")))).round())));
            out += "ms</div></div>\n        <div class=\"card\">\n          <div class=\"label\">";
            out += &esc(&json!(t("admin_stat_fraud_open")));
            out += "</div>\n          <div class=\"val";
            out += &esc(&(if truthy(&({ let a = jget(get(&l, "data").clone(), "fraudStats"); if truthy(&a) { json!(jcmp(&jget(jget(jget(get(&l, "data").clone(), "fraudStats"), "riskByLevel"), "high"), &json!(0), ">")) } else { a } })) { json!(" u-danger") } else { json!("") }));
            out += "\">\n            ";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "fraudStats")) { jadd(jadd(jget(jget(jget(get(&l, "data").clone(), "fraudStats"), "riskByLevel"), "high"), jget(jget(jget(get(&l, "data").clone(), "fraudStats"), "riskByLevel"), "medium")), jget(jget(jget(get(&l, "data").clone(), "fraudStats"), "riskByLevel"), "low")) } else { json!(0) }));
            out += "\n          </div>\n          <div class=\"sub\">";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "fraudStats")) { jget(jget(jget(get(&l, "data").clone(), "fraudStats"), "riskByLevel"), "high") } else { json!(0) }));
            out += " high-risk</div>\n        </div>\n        <div class=\"card\"><div class=\"label\">";
            out += &esc(&json!(t("admin_stat_avg_risk")));
            out += "</div><div class=\"val\">";
            out += &esc(&(if truthy(&jget(get(&l, "data").clone(), "fraudStats")) { jget(jget(get(&l, "data").clone(), "fraudStats"), "avgOpenRiskScore") } else { json!(0) }));
            out += "</div></div>\n      </div>\n\n      <div class=\"chart-card\"><canvas id=\"revenueChart\"></canvas></div>\n      <div class=\"chart-card\"><canvas id=\"growthChart\"></canvas></div>\n\n      <div class=\"chart-card\">\n        <b class=\"dz28-8\">";
            out += &esc(&json!(t("admin_recent_activity")));
            out += "</b>\n        <div class=\"table-scroll\">\n          <table class=\"ui-table ui-table--cards mini dz28-9\">\n            <thead><tr><th>";
            out += &esc(&json!(t("admin_col_admin")));
            out += "</th><th>";
            out += &esc(&json!(t("admin_col_action")));
            out += "</th><th>";
            out += &esc(&json!(t("admin_col_details")));
            out += "</th><th>";
            out += &esc(&json!(t("admin_col_time")));
            out += "</th></tr></thead>\n            <tbody>\n              ";
            for a in jarr(jget(get(&l, "data").clone(), "recentActivity")) { let a = &a;
            out += "\n                <tr><td>";
            out += &esc(&jget((*a).clone(), "admin_username"));
            out += "</td><td>";
            out += &esc(&jget((*a).clone(), "action_type"));
            out += "</td><td>";
            out += &esc(&json!(slice_utf16(&text(&({ let a = jget((*a).clone(), "details"); if truthy(&a) { a } else { json!("") } })), 60)));
            out += "</td><td>";
            out += &esc(&json!(if en { gb_datetime(Some(&jget((*a).clone(), "created_at"))) } else { locale_date(Some(&jget((*a).clone(), "created_at")), false) }));
            out += "</td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n      <script type=\"application/json\" id=\"admin-analyticsConfig\">";
            out += &text(&json!(json_safe(json!({"revenueLabels": Value::Array(jarr(jget(get(&l, "data").clone(), "revenueTrend")).iter().map(|r| { jget((*r).clone(), "day") }).collect()), "revenueDeposit": Value::Array(jarr(jget(get(&l, "data").clone(), "revenueTrend")).iter().map(|r| { json!(js_num_value(js_num(Some(&jget((*r).clone(), "deposit"))))) }).collect()), "revenueWithdraw": Value::Array(jarr(jget(get(&l, "data").clone(), "revenueTrend")).iter().map(|r| { json!(js_num_value(js_num(Some(&jget((*r).clone(), "withdraw"))))) }).collect()), "growthLabels": Value::Array(jarr(jget(get(&l, "data").clone(), "userGrowth")).iter().map(|r| { jget((*r).clone(), "day") }).collect()), "growthVals": Value::Array(jarr(jget(get(&l, "data").clone(), "userGrowth")).iter().map(|r| { json!(js_num_value(js_num(Some(&jget((*r).clone(), "new_users"))))) }).collect())}))));
            out += "</script>\n<script src=\"/js/views/admin-analytics.js\"></script>\n      ";
            }
            out += "\n\n    \n  \n";
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}))));
            out += "\n";
            out
        }
        "admin-bot-logs" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut f = Value::Null;
            let mut map = Value::Null;
            let mut merged = Value::Null;
            let mut qs_val = Value::Null;
            let mut rows = Value::Null;
            let mut s = Value::Null;
            let mut userLabel = Value::Null;
            let mut out = String::new();

            f = if truthy(get(&l, "filters")) { get(&l, "filters").clone() } else { json!({}) };
            s = if truthy(get(&l, "summary")) { get(&l, "summary").clone() } else { json!({"last24h": 0, "high24h": 0, "blocked24h": 0}) };
            rows = json!(({
                let logs = jarr(get(&l, "logs").clone());
                if logs.is_empty() {
                    format!("<tr><td colspan=\"7\" class=\"text-center is-center is-muted\">{}</td></tr>", t("abl_no_activity"))
                } else {
                    logs.iter().map(|lg| {
                        let user_label = if truthy(get(lg, "username")) {
                            format!("<a href=\"/admin/users/{}\" class=\"font-semibold u-brand hover:underline\">{}</a>", text(get(lg, "user_id")), esc_html_q(get(lg, "username")))
                        } else { format!("<span class=\"u-text-2\">{}</span>", t("ap5_guest")) };
                        let risk = text(get(lg, "risk_level"));
                        let risk_cls = match risk.as_str() { "high" => "u-bg-danger-soft u-danger", "medium" => "u-bg-warning-soft u-warning", _ => "u-bg-elevated u-text-2" };
                        let risk_badge = format!("<span class=\"px-3 py-1 text-xs font-bold rounded-full {}\">{}</span>", risk_cls, esc_html_q(&json!(or(get(lg, "risk_level"), "").to_uppercase())));
                        let signals = jarr(get(lg, "signal_types").clone()).iter().map(|x| format!("<span class=\"ui-badge ui-badge--neutral mr-1\">{}</span>", esc_html_q(x))).collect::<Vec<_>>().join("");
                        format!("<tr class=\"align-top\"><td class=\"font-mono is-muted u-mono\">{}</td><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"\">{}</td><td class=\"max-w-xs\">{}<p class=\"text-xs u-text-2 mt-1\">{}</p></td><td class=\"text-center is-center\">{}</td><td class=\"is-muted\">{}</td></tr>",
                            esc_html_q(&json!(or(get(lg, "ip"), "-"))), user_label,
                            esc_html_q(&json!(or(get(lg, "endpoint"), "-"))), risk_badge, signals,
                            esc_html_q(get(lg, "reason")),
                            if truthy(get(lg, "blocked")) { format!("<span class=\"ui-badge ui-badge--danger\">{}</span>", t("abl_captcha_blocked")) } else { format!("<span class=\"ui-badge ui-badge--neutral\">{}</span>", t("adm_passed")) },
                            us_date(lg.get("created_at"), false))
                    }).collect::<Vec<_>>().join("")
                }
            }));
            qs_val = json!(["risk_level", "endpoint", "ip", "from", "to"].iter()
                .map(|k| format!("{}={}", k, encode_uri(&or(get(&f, k), "")))).collect::<Vec<_>>().join("&"));
            out += "\n";
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"pageId": json!("bot-logs"), "title": json!(t("ap5_bot_activity")), "active": json!("bot-logs"), "body": json!(({ let mut __tpl = String::new(); __tpl += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">"; __tpl += &text(&json!(t("abl_subtitle"))); __tpl += "</p>\n        </div>\n    </div>\n\n    <div class=\"grid grid-cols-3 gap-4 mb-6\">\n        <div class=\"ui-card p-5\">\n            <p class=\"text-xs u-text-2\">"; __tpl += &text(&json!(t("abl_total_24h"))); __tpl += "</p>\n            <p class=\"text-2xl font-bold u-text-1 mt-1\">"; __tpl += &text(&({ let a = jget(s.clone(), "last24h"); if truthy(&a) { a } else { json!(0) } })); __tpl += "</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-xs u-text-2\">"; __tpl += &text(&json!(t("abl_high_risk_24h"))); __tpl += "</p>\n            <p class=\"text-2xl font-bold "; __tpl += &text(&(if truthy(&json!(jcmp(&jget(s.clone(), "high24h"), &json!(0), ">"))) { json!("u-danger") } else { json!("u-text-1") })); __tpl += " mt-1\">"; __tpl += &text(&({ let a = jget(s.clone(), "high24h"); if truthy(&a) { a } else { json!(0) } })); __tpl += "</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-xs u-text-2\">"; __tpl += &text(&json!(t("abl_captcha_24h"))); __tpl += "</p>\n            <p class=\"text-2xl font-bold u-text-1 mt-1\">"; __tpl += &text(&({ let a = jget(s.clone(), "blocked24h"); if truthy(&a) { a } else { json!(0) } })); __tpl += "</p>\n        </div>\n    </div>\n\n    <form method=\"GET\" action=\"/admin/bot-logs\" class=\"flex flex-wrap gap-3 mb-6\">\n        <select name=\"risk_level\" class=\"ui-select\">\n            <option value=\"\">"; __tpl += &text(&json!(t("abl_all_risk"))); __tpl += "</option>\n            <option value=\"high\" "; __tpl += &text(&(if truthy(&json!(strict_eq(Some(&jget(f.clone(), "risk_level")), Some(&json!("high"))))) { json!("selected") } else { json!("") })); __tpl += ">"; __tpl += &text(&json!(t("ap5_high"))); __tpl += "</option>\n            <option value=\"medium\" "; __tpl += &text(&(if truthy(&json!(strict_eq(Some(&jget(f.clone(), "risk_level")), Some(&json!("medium"))))) { json!("selected") } else { json!("") })); __tpl += ">"; __tpl += &text(&json!(t("ap5_medium"))); __tpl += "</option>\n            <option value=\"low\" "; __tpl += &text(&(if truthy(&json!(strict_eq(Some(&jget(f.clone(), "risk_level")), Some(&json!("low"))))) { json!("selected") } else { json!("") })); __tpl += ">"; __tpl += &text(&json!(t("ap5_low"))); __tpl += "</option>\n        </select>\n        <select name=\"endpoint\" class=\"ui-select\">\n            <option value=\"\">"; __tpl += &text(&json!(t("abl_all_endpoints"))); __tpl += "</option>\n            <option value=\"/login\" "; __tpl += &text(&(if truthy(&json!(strict_eq(Some(&jget(f.clone(), "endpoint")), Some(&json!("/login"))))) { json!("selected") } else { json!("") })); __tpl += ">/login</option>\n            <option value=\"/register\" "; __tpl += &text(&(if truthy(&json!(strict_eq(Some(&jget(f.clone(), "endpoint")), Some(&json!("/register"))))) { json!("selected") } else { json!("") })); __tpl += ">/register</option>\n        </select>\n        <input type=\"text\" name=\"ip\" value=\""; __tpl += &text(&json!(esc_html_q(&({ let a = jget(f.clone(), "ip"); if truthy(&a) { a } else { json!("") } })))); __tpl += "\" placeholder=\""; __tpl += &text(&json!(t("abl_ip_placeholder"))); __tpl += "\"\n               class=\"ui-input w-40\">\n        <input type=\"date\" name=\"from\" value=\""; __tpl += &text(&json!(esc_html_q(&({ let a = jget(f.clone(), "from"); if truthy(&a) { a } else { json!("") } })))); __tpl += "\" class=\"ui-input\">\n        <input type=\"date\" name=\"to\" value=\""; __tpl += &text(&json!(esc_html_q(&({ let a = jget(f.clone(), "to"); if truthy(&a) { a } else { json!("") } })))); __tpl += "\" class=\"ui-input\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">"; __tpl += &text(&json!(t("ash_filter"))); __tpl += "</button>\n        "; __tpl += &text(&(if truthy(&({ let a = ({ let a = ({ let a = ({ let a = jget(f.clone(), "risk_level"); if truthy(&a) { a } else { jget(f.clone(), "endpoint") } }); if truthy(&a) { a } else { jget(f.clone(), "ip") } }); if truthy(&a) { a } else { jget(f.clone(), "from") } }); if truthy(&a) { a } else { jget(f.clone(), "to") } })) { jadd(jadd(json!("<a href=\"/admin/bot-logs\" class=\"ui-btn ui-btn--secondary\">"), json!(t("ash_reset"))), json!("</a>")) } else { json!("") })); __tpl += "\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">IP</th>\n                    <th class=\"text-left is-muted\">"; __tpl += &text(&json!(t("ap5_user"))); __tpl += "</th>\n                    <th class=\"text-left is-muted\">"; __tpl += &text(&json!(t("ap5_endpoint"))); __tpl += "</th>\n                    <th class=\"text-left is-muted\">"; __tpl += &text(&json!(t("ap5_risk"))); __tpl += "</th>\n                    <th class=\"text-left is-muted\">"; __tpl += &text(&json!(t("ap5_signals"))); __tpl += "</th>\n                    <th class=\"text-center is-center is-muted\">"; __tpl += &text(&json!(t("ap5_result"))); __tpl += "</th>\n                    <th class=\"text-left is-muted\">"; __tpl += &text(&json!(t("ap5_date"))); __tpl += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">"; __tpl += &text(&rows.clone()); __tpl += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3 mt-6\">\n        "; __tpl += &text(&(if truthy(&json!(jcmp(&get(&l, "page").clone(), &json!(1), ">"))) { jadd(jadd(jadd(jadd(jadd(jadd(json!("<a href=\"/admin/bot-logs?page="), json!(js_num_value(js_num(Some(&get(&l, "page").clone())) - js_num(Some(&json!(1)))))), json!("&")), qs_val.clone()), json!("\" class=\"ui-btn ui-btn--secondary\">← ")), json!(t("ash_prev_page"))), json!("</a>")) } else { json!("") })); __tpl += "\n        <span class=\"px-4 py-2 text-sm u-text-2\">"; __tpl += &text(&json!(js_replace(&text(&json!(js_replace(&text(&json!(t("ash_page_x_y"))), "{page}", &text(&get(&l, "page").clone())))), "{pages}", &text(&get(&l, "totalPages").clone())))); __tpl += "</span>\n        "; __tpl += &text(&(if truthy(&json!(jcmp(&get(&l, "page").clone(), &get(&l, "totalPages").clone(), "<"))) { jadd(jadd(jadd(jadd(jadd(jadd(json!("<a href=\"/admin/bot-logs?page="), jadd(get(&l, "page").clone(), json!(1))), json!("&")), qs_val.clone()), json!("\" class=\"ui-btn ui-btn--secondary\">")), json!(t("ash_next_page"))), json!(" →</a>")) } else { json!("") })); __tpl += "\n    </div>\n</div>\n"; __tpl }))}))));
            out += "\n";
            out
        }
        "admin-deposits" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut actions = Value::Null;
            let mut pendingRows = Value::Null;
            let mut recentRows = Value::Null;
            let mut safeMethod = Value::Null;
            let mut safeTrxId = Value::Null;
            let mut safeUsername = Value::Null;
            let mut statusColor = Value::Null;
            let mut statusLabel = Value::Null;
            let mut out = String::new();

            pendingRows = json!(({
                let rows = jarr(get(&l, "pendingDeposits").clone()).iter().map(|d| nb4_dep_row(d, true, &t)).collect::<Vec<_>>().join("");
                if rows.is_empty() { format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("adp_no_pending")) } else { rows }
            }));
            recentRows = json!(jarr(get(&l, "recentDeposits").clone()).iter().map(|d| nb4_dep_row(d, false, &t)).collect::<Vec<_>>().join(""));
            out += "\n";
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"pageId": json!("deposits"), "title": json!(t("ap5_deposits_management")), "active": json!("deposits"), "body": json!(({ let mut __tpl = String::new(); __tpl += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex justify-between items-center mb-6\">\n        <div>\n            <h2 class=\"text-2xl font-semibold\">"; __tpl += &text(&json!(t("ap5_deposits_management"))); __tpl += "</h2>\n            <p class=\"text-sm u-text-2\">"; __tpl += &text(&({ let a = get(&l, "pendingCount").clone(); if truthy(&a) { a } else { json!(0) } })); __tpl += " pending deposits • Total pending: ৳ "; __tpl += &text(&json!(locale_num(Some(&({ let a = get(&l, "pendingTotal").clone(); if truthy(&a) { a } else { json!(0) } })), true))); __tpl += "</p>\n        </div>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto mb-8\">\n        <div class=\"px-6 py-4 border-b u-border font-semibold u-text-1\">"; __tpl += &text(&json!(t("awd_pending"))); __tpl += " ("; __tpl += &text(&({ let a = get(&l, "pendingCount").clone(); if truthy(&a) { a } else { json!(0) } })); __tpl += ")</div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_user_txn_id"))); __tpl += "</th>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_amount"))); __tpl += "</th>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_method"))); __tpl += "</th>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_date"))); __tpl += "</th>\n                    <th class=\"text-center is-center\">"; __tpl += &text(&json!(t("ap5_status"))); __tpl += "</th>\n                    <th class=\"text-center w-48 is-center\">"; __tpl += &text(&json!(t("ap5_actions"))); __tpl += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y\">"; __tpl += &text(&pendingRows.clone()); __tpl += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"ui-card p-5 mb-6\">\n        <form method=\"GET\" action=\"/admin/deposits\" class=\"flex flex-wrap items-end gap-3\">\n            <div>\n                <label class=\"block text-xs font-medium u-text-2 mb-1\">"; __tpl += &text(&json!(t("ash_start_date"))); __tpl += "</label>\n                <input type=\"date\" name=\"from\" value=\""; __tpl += &text(&json!(esc_html_q(&({ let a = get(&l, "filterFrom").clone(); if truthy(&a) { a } else { json!("") } })))); __tpl += "\" class=\"ui-input\">\n            </div>\n            <div>\n                <label class=\"block text-xs font-medium u-text-2 mb-1\">"; __tpl += &text(&json!(t("ash_end_date"))); __tpl += "</label>\n                <input type=\"date\" name=\"to\" value=\""; __tpl += &text(&json!(esc_html_q(&({ let a = get(&l, "filterTo").clone(); if truthy(&a) { a } else { json!("") } })))); __tpl += "\" class=\"ui-input\">\n            </div>\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-success\">🔍 "; __tpl += &text(&json!(t("ash_filter_btn"))); __tpl += "</button>\n            "; __tpl += &text(&(if truthy(&({ let a = get(&l, "filterFrom").clone(); if truthy(&a) { a } else { get(&l, "filterTo").clone() } })) { jadd(jadd(json!("<a href=\"/admin/deposits\" class=\"ui-btn ui-btn--secondary\">✕ "), json!(t("ash_clear"))), json!("</a>")) } else { json!("") })); __tpl += "\n        </form>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <div class=\"px-6 py-4 border-b u-border font-semibold u-text-1\">"; __tpl += &text(&(if truthy(&({ let a = get(&l, "filterFrom").clone(); if truthy(&a) { a } else { get(&l, "filterTo").clone() } })) { json!(t("ash_filtered_results")) } else { json!(t("ash_recent_30")) })); __tpl += "</div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_user_txn_id"))); __tpl += "</th>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_amount"))); __tpl += "</th>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_method"))); __tpl += "</th>\n                    <th class=\"text-left\">"; __tpl += &text(&json!(t("ap5_date"))); __tpl += "</th>\n                    <th class=\"text-center is-center\">"; __tpl += &text(&json!(t("ap5_status"))); __tpl += "</th>\n                    <th class=\"text-center w-48 is-center\">"; __tpl += &text(&json!(t("ap5_actions"))); __tpl += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y\">"; __tpl += &text(&recentRows.clone()); __tpl += "</tbody>\n        </table>\n    </div>\n</div>\n\n<script src=\"/js/views/admin-deposits.js\"></script>\n"; __tpl }))}))));
            out += "\n";
            out
        }
        "admin-popups" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"pageId": json!("popups"), "part": json!("open"), "title": json!(t("admin_title_popups")), "active": json!("popups"), "pageHeader": json!({"phTitle": json!(t("admin_title_popups")), "phSubtitle": json!(t("admin_popup_subtitle"))})}))));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if truthy(&get(&l, "error").clone()) {
            out += "<div class=\"pop-msg-err\">";
            out += &esc(&get(&l, "error").clone());
            out += "</div>";
            }
            out += "\n      ";
            if truthy(&get(&l, "saved").clone()) {
            out += "<div class=\"pop-msg-ok\">";
            out += &esc(&json!(t("admin_msg_saved")));
            out += "</div>";
            }
            out += "\n      <div class=\"pop-msg-warn\">";
            out += &esc(&json!(t("admin_popup_media_warn")));
            out += "</div>\n\n      <div class=\"pop-split\">\n        <div>\n          <!-- ============ সেটিংস: ফ্রেম + সময় ============ -->\n          <form method=\"POST\" action=\"/admin/popups/settings\" id=\"popSettingsForm\" class=\"pop-box\">\n            <h3><i class=\"fas fa-sliders\"></i> ";
            out += &esc(&json!(t("admin_popup_settings_heading")));
            out += "</h3>\n\n            <label class=\"pop-check\"><input type=\"checkbox\" name=\"enabled\" ";
            out += &esc(&(if truthy(&jget(get(&l, "settings").clone(), "enabled")) { json!("checked") } else { json!("") }));
            out += "> ";
            out += &esc(&json!(t("admin_popup_enabled")));
            out += "</label>\n\n            <h3>";
            out += &esc(&json!(t("admin_popup_sect_timing")));
            out += "</h3>\n            <div class=\"pop-grid\">\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_delay")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"delaySeconds\" min=\"0\" max=\"60\" step=\"0.1\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "delaySeconds"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_slide_seconds")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"slideSeconds\" min=\"1\" max=\"120\" step=\"1\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "slideSeconds"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_interval")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"showIntervalHours\" min=\"0\" max=\"720\" step=\"1\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "showIntervalHours"));
            out += "\"></div>\n            </div>\n            <label class=\"pop-check\"><input type=\"checkbox\" name=\"autoAdvance\" ";
            out += &esc(&(if truthy(&jget(get(&l, "settings").clone(), "autoAdvance")) { json!("checked") } else { json!("") }));
            out += "> ";
            out += &esc(&json!(t("admin_popup_auto_advance")));
            out += "</label>\n            <label class=\"pop-check\"><input type=\"checkbox\" name=\"autoClose\" ";
            out += &esc(&(if truthy(&jget(get(&l, "settings").clone(), "autoClose")) { json!("checked") } else { json!("") }));
            out += "> ";
            out += &esc(&json!(t("admin_popup_auto_close")));
            out += "</label>\n\n            <h3>";
            out += &esc(&json!(t("admin_popup_sect_frame")));
            out += "</h3>\n            <div class=\"pop-grid\">\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_shape")));
            out += "</label>\n                <select class=\"ui-select\" name=\"shape\">\n                  ";
            for k in jarr(Value::Array(vec![json!("auto"), json!("portrait"), json!("tall"), json!("square"), json!("landscape"), json!("wide")])) { let k = &k;
            out += "\n                    <option value=\"";
            out += &esc(&(*k).clone());
            out += "\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "settings").clone(), "shape")), Some(&(*k).clone())))) { json!("selected") } else { json!("") }));
            out += ">";
            out += &esc(&json!(t(&text(&jadd(json!("admin_popup_shape_"), (*k).clone())))));
            out += "</option>\n                  ";
            }
            out += "\n                </select></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_fit")));
            out += "</label>\n                <select class=\"ui-select\" name=\"imageFit\">\n                  <option value=\"cover\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "settings").clone(), "imageFit")), Some(&json!("cover"))))) { json!("selected") } else { json!("") }));
            out += ">";
            out += &esc(&json!(t("admin_popup_fit_cover")));
            out += "</option>\n                  <option value=\"contain\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "settings").clone(), "imageFit")), Some(&json!("contain"))))) { json!("selected") } else { json!("") }));
            out += ">";
            out += &esc(&json!(t("admin_popup_fit_contain")));
            out += "</option>\n                </select></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_position")));
            out += "</label>\n                <select class=\"ui-select\" name=\"position\">\n                  ";
            for k in jarr(Value::Array(vec![json!("center"), json!("top"), json!("bottom")])) { let k = &k;
            out += "\n                    <option value=\"";
            out += &esc(&(*k).clone());
            out += "\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "settings").clone(), "position")), Some(&(*k).clone())))) { json!("selected") } else { json!("") }));
            out += ">";
            out += &esc(&json!(t(&text(&jadd(json!("admin_popup_pos_"), (*k).clone())))));
            out += "</option>\n                  ";
            }
            out += "\n                </select></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_animation")));
            out += "</label>\n                <select class=\"ui-select\" name=\"animation\">\n                  ";
            for k in jarr(Value::Array(vec![json!("fade"), json!("zoom"), json!("slide"), json!("none")])) { let k = &k;
            out += "\n                    <option value=\"";
            out += &esc(&(*k).clone());
            out += "\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&jget(get(&l, "settings").clone(), "animation")), Some(&(*k).clone())))) { json!("selected") } else { json!("") }));
            out += ">";
            out += &esc(&json!(t(&text(&jadd(json!("admin_popup_anim_"), (*k).clone())))));
            out += "</option>\n                  ";
            }
            out += "\n                </select></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_max_width")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"maxWidthPx\" min=\"200\" max=\"900\" step=\"10\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "maxWidthPx"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_radius")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"radiusPx\" min=\"0\" max=\"48\" step=\"1\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "radiusPx"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_border_width")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"borderWidthPx\" min=\"0\" max=\"16\" step=\"1\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "borderWidthPx"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_border_color")));
            out += "</label>\n                <input type=\"color\" name=\"borderColor\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "borderColor"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_frame_bg")));
            out += "</label>\n                <input type=\"color\" name=\"frameBg\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "frameBg"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_overlay")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"overlayOpacity\" min=\"0\" max=\"95\" step=\"5\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "overlayOpacity"));
            out += "\"></div>\n              <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_blur")));
            out += "</label>\n                <input class=\"ui-input\" type=\"number\" name=\"blurPx\" min=\"0\" max=\"20\" step=\"1\" value=\"";
            out += &esc(&jget(get(&l, "settings").clone(), "blurPx"));
            out += "\"></div>\n            </div>\n            <label class=\"pop-check\"><input type=\"checkbox\" name=\"showCaption\" ";
            out += &esc(&(if truthy(&jget(get(&l, "settings").clone(), "showCaption")) { json!("checked") } else { json!("") }));
            out += "> ";
            out += &esc(&json!(t("admin_popup_show_caption")));
            out += "</label>\n            <label class=\"pop-check\"><input type=\"checkbox\" name=\"showDots\" ";
            out += &esc(&(if truthy(&jget(get(&l, "settings").clone(), "showDots")) { json!("checked") } else { json!("") }));
            out += "> ";
            out += &esc(&json!(t("admin_popup_show_dots")));
            out += "</label>\n            <label class=\"pop-check\"><input type=\"checkbox\" name=\"showNav\" ";
            out += &esc(&(if truthy(&jget(get(&l, "settings").clone(), "showNav")) { json!("checked") } else { json!("") }));
            out += "> ";
            out += &esc(&json!(t("admin_popup_show_nav")));
            out += "</label>\n\n            <button class=\"pop-btn\" type=\"submit\"><i class=\"fas fa-floppy-disk\"></i> ";
            out += &esc(&json!(t("admin_popup_save_settings")));
            out += "</button>\n          </form>\n\n          <form method=\"POST\" action=\"/admin/popups/reset-views\" class=\"pop-box\" data-confirm=\"";
            out += &esc(&json!(t("admin_popup_reset_confirm")));
            out += "\">\n            <h3><i class=\"fas fa-rotate\"></i> ";
            out += &esc(&json!(t("admin_popup_reset_views")));
            out += "</h3>\n            <p class=\"pop-sub\">";
            out += &esc(&json!(t("admin_popup_reset_hint")));
            out += "</p>\n            <button class=\"pop-btn pop-btn-sec\" type=\"submit\">";
            out += &esc(&json!(t("admin_popup_reset_views")));
            out += "</button>\n          </form>\n\n          <!-- ============ নতুন স্লাইড ============ -->\n          <div class=\"pop-box\">\n            <h3><i class=\"fas fa-plus\"></i> ";
            out += &esc(&json!(t("admin_popup_add_heading")));
            out += "</h3>\n            <form method=\"POST\" action=\"/admin/popups/slides/create\" data-popup-slide-form>\n              <label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_image")));
            out += "</label>\n              <input type=\"text\" name=\"image_url\" required data-popup-image-url class=\"ui-input pop-mb\">\n              <div class=\"pop-grid\">\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_title_bn")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"title_bn\" maxlength=\"200\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_title_en")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"title_en\" maxlength=\"200\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_text_bn")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"text_bn\" maxlength=\"600\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_text_en")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"text_en\" maxlength=\"600\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_link")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"link_url\" maxlength=\"1000\" placeholder=\"";
            out += &esc(&json!(t("admin_popup_ph_link")));
            out += "\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_duration")));
            out += "</label><input class=\"ui-input\" type=\"number\" name=\"duration_seconds\" min=\"1\" max=\"120\" step=\"1\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_starts")));
            out += "</label><input class=\"ui-input\" type=\"datetime-local\" name=\"starts_at\"></div>\n                <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_expires")));
            out += "</label><input class=\"ui-input\" type=\"datetime-local\" name=\"expires_at\"></div>\n              </div>\n              <button class=\"pop-btn\" type=\"submit\"><i class=\"fas fa-plus\"></i> ";
            out += &esc(&json!(t("admin_popup_add_btn")));
            out += "</button>\n            </form>\n          </div>\n\n          <!-- ============ স্লাইড তালিকা ============ -->\n          <div class=\"pop-box\">\n            <h3><i class=\"fas fa-images\"></i> ";
            out += &esc(&json!(t("admin_popup_slides_heading")));
            out += " (";
            out += &esc(&json!(jlen(&get(&l, "slides").clone()) as i64));
            out += ")</h3>\n            ";
            if truthy(&json!(!truthy(&json!(jlen(&get(&l, "slides").clone()) as i64)))) {
            out += "<p class=\"pop-sub\">";
            out += &esc(&json!(t("admin_popup_no_slides")));
            out += "</p>";
            }
            out += "\n            ";
            out += "\n            ";
            for (idx, s) in jarr(get(&l, "slides").clone()).into_iter().enumerate() { let s = &s; let idx = json!(idx as i64);
            out += "\n              <div class=\"pop-slide ";
            out += &esc(&(if truthy(&jget((*s).clone(), "active")) { json!("") } else { json!("off") }));
            out += "\">\n                <img class=\"pop-thumb\" src=\"";
            out += &esc(&jget((*s).clone(), "image_url"));
            out += "\" alt=\"\">\n                <div>\n                  <div class=\"pop-slide-title\">#";
            out += &esc(&jadd(idx.clone(), json!(1)));
            out += " · ";
            out += &esc(&({ let a = ({ let a = jget((*s).clone(), "title_bn"); if truthy(&a) { a } else { jget((*s).clone(), "title_en") } }); if truthy(&a) { a } else { json!("—") } }));
            out += "\n                    ";
            if truthy(&jget((*s).clone(), "active")) {
            out += "<span class=\"pop-badge-on\">● ";
            out += &esc(&json!(t("admin_status_active")));
            out += "</span>";
            } else {
            out += "<span class=\"pop-badge-off\">○ ";
            out += &esc(&json!(t("admin_status_inactive")));
            out += "</span>";
            }
            out += "</div>\n                  <div class=\"pop-slide-meta\">";
            out += &esc(&jget((*s).clone(), "image_url"));
            out += "</div>\n                  <form class=\"pop-inline\" method=\"POST\" action=\"/admin/popups/slides/";
            out += &esc(&jget((*s).clone(), "id"));
            out += "/move\"><input type=\"hidden\" name=\"dir\" value=\"up\"><button class=\"pop-btn pop-btn-sec pop-btn-sm\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&idx.clone()), Some(&json!(0))))) { json!("disabled") } else { json!("") }));
            out += " title=\"";
            out += &esc(&json!(t("admin_popup_move_up")));
            out += "\"><i class=\"fas fa-arrow-up\"></i></button></form>\n                  <form class=\"pop-inline\" method=\"POST\" action=\"/admin/popups/slides/";
            out += &esc(&jget((*s).clone(), "id"));
            out += "/move\"><input type=\"hidden\" name=\"dir\" value=\"down\"><button class=\"pop-btn pop-btn-sec pop-btn-sm\" ";
            out += &esc(&(if truthy(&json!(strict_eq(Some(&idx.clone()), Some(&json!(js_num_value(js_num(Some(&json!(jlen(&get(&l, "slides").clone()) as i64))) - js_num(Some(&json!(1))))))))) { json!("disabled") } else { json!("") }));
            out += " title=\"";
            out += &esc(&json!(t("admin_popup_move_down")));
            out += "\"><i class=\"fas fa-arrow-down\"></i></button></form>\n                  <form class=\"pop-inline\" method=\"POST\" action=\"/admin/popups/slides/";
            out += &esc(&jget((*s).clone(), "id"));
            out += "/toggle\"><button class=\"pop-btn pop-btn-sec pop-btn-sm\">";
            out += &esc(&(if truthy(&jget((*s).clone(), "active")) { json!(t("admin_popup_disable")) } else { json!(t("admin_popup_enable")) }));
            out += "</button></form>\n                  <form class=\"pop-inline\" method=\"POST\" action=\"/admin/popups/slides/";
            out += &esc(&jget((*s).clone(), "id"));
            out += "/delete\" data-confirm=\"";
            out += &esc(&json!(t("ant_delete_confirm")));
            out += "\"><button class=\"pop-btn pop-btn-danger pop-btn-sm\">";
            out += &esc(&json!(t("admin_btn_delete")));
            out += "</button></form>\n\n                  <details class=\"pop-edit\">\n                    <summary>";
            out += &esc(&json!(t("admin_popup_edit")));
            out += "</summary>\n                    <form method=\"POST\" action=\"/admin/popups/slides/";
            out += &esc(&jget((*s).clone(), "id"));
            out += "/update\" data-popup-slide-form>\n                      <label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_image")));
            out += "</label>\n                      <input class=\"ui-input\" type=\"text\" name=\"image_url\" required data-popup-image-url value=\"";
            out += &esc(&jget((*s).clone(), "image_url"));
            out += "\">\n                      <div class=\"pop-grid\">\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_title_bn")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"title_bn\" maxlength=\"200\" value=\"";
            out += &esc(&({ let a = jget((*s).clone(), "title_bn"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_title_en")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"title_en\" maxlength=\"200\" value=\"";
            out += &esc(&({ let a = jget((*s).clone(), "title_en"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_text_bn")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"text_bn\" maxlength=\"600\" value=\"";
            out += &esc(&({ let a = jget((*s).clone(), "text_bn"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_text_en")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"text_en\" maxlength=\"600\" value=\"";
            out += &esc(&({ let a = jget((*s).clone(), "text_en"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_link")));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"link_url\" maxlength=\"1000\" value=\"";
            out += &esc(&({ let a = jget((*s).clone(), "link_url"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_duration")));
            out += "</label><input class=\"ui-input\" type=\"number\" name=\"duration_seconds\" min=\"1\" max=\"120\" step=\"1\" value=\"";
            out += &esc(&({ let a = jget((*s).clone(), "duration_seconds"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_starts")));
            out += "</label><input class=\"ui-input\" type=\"datetime-local\" name=\"starts_at\" value=\"";
            out += &esc(&json!(nb4_dhaka_input(&jget((*s).clone(), "starts_at"))));
            out += "\"></div>\n                        <div><label class=\"pop-label\">";
            out += &esc(&json!(t("admin_popup_expires")));
            out += "</label><input class=\"ui-input\" type=\"datetime-local\" name=\"expires_at\" value=\"";
            out += &esc(&json!(nb4_dhaka_input(&jget((*s).clone(), "expires_at"))));
            out += "\"></div>\n                      </div>\n                      <button class=\"pop-btn pop-btn-sm\" type=\"submit\">";
            out += &esc(&json!(t("admin_popup_save_slide")));
            out += "</button>\n                    </form>\n                  </details>\n                </div>\n              </div>\n            ";
            }
            out += "\n          </div>\n        </div>\n\n        <!-- ============ লাইভ প্রিভিউ ============ -->\n        <div class=\"pop-box\">\n          <h3><i class=\"fas fa-eye\"></i> ";
            out += &esc(&json!(t("admin_popup_preview")));
            out += "</h3>\n          <p class=\"pop-sub\">";
            out += &esc(&json!(t("admin_popup_preview_hint")));
            out += "</p>\n          <div class=\"pop-preview-stage\" id=\"popPvStage\">\n            <div class=\"pop-pv-box\" id=\"popPvBox\">\n              <div class=\"pop-pv-media\" id=\"popPvMedia\"><img class=\"pop-pv-img\" id=\"popPvImg\" alt=\"\" src=\"";
            out += &esc(&({ let a = jget(({ let a = ({ let a = jarr(get(&l, "slides").clone()).into_iter().find(|s| truthy(&{ jget((*s).clone(), "active") })).unwrap_or(Value::Null); if truthy(&a) { a } else { jidx(get(&l, "slides").clone(), &json!(0)) } }); if truthy(&a) { a } else { json!({}) } }), "image_url"); if truthy(&a) { a } else { json!("") } }));
            out += "\"></div>\n              <div class=\"pop-pv-cap\" id=\"popPvCap\"><b>";
            out += &esc(&({ let a = jget(({ let a = ({ let a = jarr(get(&l, "slides").clone()).into_iter().find(|s| truthy(&{ jget((*s).clone(), "active") })).unwrap_or(Value::Null); if truthy(&a) { a } else { jidx(get(&l, "slides").clone(), &json!(0)) } }); if truthy(&a) { a } else { json!({}) } }), "title_bn"); if truthy(&a) { a } else { json!("") } }));
            out += "</b><span>";
            out += &esc(&({ let a = jget(({ let a = ({ let a = jarr(get(&l, "slides").clone()).into_iter().find(|s| truthy(&{ jget((*s).clone(), "active") })).unwrap_or(Value::Null); if truthy(&a) { a } else { jidx(get(&l, "slides").clone(), &json!(0)) } }); if truthy(&a) { a } else { json!({}) } }), "text_bn"); if truthy(&a) { a } else { json!("") } }));
            out += "</span></div>\n              <div class=\"pop-pv-dots\" id=\"popPvDots\"><i class=\"on\"></i><i></i><i></i></div>\n              <div class=\"pop-pv-nav\" id=\"popPvNav\"><span>";
            out += &esc(&json!(t("admin_popup_prev")));
            out += "</span><span class=\"next\">";
            out += &esc(&json!(t("admin_popup_next")));
            out += "</span></div>\n            </div>\n          </div>\n        </div>\n      </div>\n\n    \n  \n  <script type=\"application/json\" id=\"admin-popupsConfig\">";
            out += &text(&json!(json_safe(json!({"ratios": get(&l, "ratios").clone()}))));
            out += "</script>\n  <script src=\"/js/views/admin-popups.js\"></script>\n";
            out += &text(&json!(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}))));
            out += "\n";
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
fn or<'a>(v: &'a Value, fallback: &'a str) -> String { if truthy(v) { text(v) } else { fallback.into() } }
/// en-US তারিখ: "Nov 14, 2023, 10:13 PM" (second থাকলে সেকেন্ডসহ)
fn us_date(v: Option<&Value>, second: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {d}, {y}, {h12}:{min:02}{} {}", MON[(m - 1) as usize],
        if second { format!(":{sec:02}") } else { String::new() }, if h < 12 { "AM" } else { "PM" })
}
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
/// intl.js en-IN ২ ঘর দশমিক (Number(n || 0).toLocaleString('en-IN', {min:2,max:2}))
fn money2(v: &Value) -> String {
    let n = if truthy(v) { js_num(Some(v)) } else { 0.0 };
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.2}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, "00"));
    format!("{}{}.{frac}", if n < 0.0 { "-" } else { "" }, group_num(whole, false))
}
/// intl.js new Date(v).toLocaleString('en-GB') (UTC)
fn gb_datetime(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}")
}
/// JS slice(0, 120)
/// JS slice(0, n) UTF-16 এককে
fn slice_utf16(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}
/// JS JSON.stringify-এর সংখ্যা: NaN/Infinity হলে null, পূর্ণ হলে দশমিক ছাড়া
fn js_num_value(n: f64) -> Value {
    if !n.is_finite() { Value::Null }
    else if n == n.trunc() && n.abs() < 9.007_199_254_740_992e15 { json!(n as i64) }
    else { json!(n) }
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
/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}
/// admin-layout include
fn admin_layout(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    crate::partials::render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}
/// legacy-admins-এর নিজের esc(): " → &quot;, একক উদ্ধৃতি ছোঁয় না
/// escapeHtml (news-detail/role-edit): " → &quot;, ' → &#39;, null হলে খালি
fn esc_html_q(v: &Value) -> String {
    if v.is_null() { return String::new(); }
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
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
/// popups dhaka(): ঢাকা সময়ে datetime-local মান
fn nb4_dhaka_input(v: &Value) -> String {
    if !truthy(v) { return String::new(); }
    let Some(ms) = date_ms(Some(v)) else { return String::new() };
    let (y, m, d, h, min, _) = ymd_hms(ms + 6 * 3_600_000);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}")
}
/// deposits depRow
fn nb4_dep_row(d: &Value, is_pending: bool, t: &dyn Fn(&str) -> String) -> String {
    let status = text(get(d, "status"));
    let (color, label) = match status.as_str() {
        "approved" => ("u-bg-success-soft u-success", "Approved"),
        "rejected" => ("u-bg-danger-soft u-danger", "Rejected"),
        _ => ("u-bg-warning-soft u-warning", "Pending"),
    };
    let actions = if is_pending {
        format!("<div class=\"flex justify-center gap-2\"><button data-deposit-approve=\"{}\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">{}</button><button data-deposit-reject=\"{}\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></div>",
            num_str(js_num(d.get("id"))), t("ap5_approve"), num_str(js_num(d.get("id"))), t("ap5_reject"))
    } else {
        format!("<span class=\"text-xs u-text-2 font-medium\">{label}</span>")
    };
    let trx = if truthy(get(d, "transaction_id")) {
        format!("<div class=\"mt-1\"><span class=\"trx-id\" role=\"button\" tabindex=\"0\" title=\"{}\">{}</span></div>",
            t("tap_to_copy"), esc_html_q(get(d, "transaction_id")))
    } else { String::new() };
    format!("<tr id=\"dep-row-{}\"><td class=\"\"><div class=\"font-semibold\">{}</div><div class=\"text-xs u-text-2\">#{} • DEP{}</div></td><td class=\"font-mono u-success u-mono u-strong\">৳ {}</td><td class=\"\">{}{}</td><td class=\"\">{}</td><td class=\"text-center is-center\"><span class=\"px-3 py-1 text-xs font-bold rounded-full {}\">{}</span></td><td class=\"\">{}</td></tr>",
        text(get(d, "id")), esc_html_q(get(d, "username")), text(get(d, "user_id")), text(get(d, "id")),
        locale_num(d.get("amount"), true),
        esc_html_q(&json!(or(get(d, "method"), "-"))), trx,
        nb4_dep_date(d.get("created_at")), color, label, actions)
}
fn num_str(n: f64) -> String {
    if n.is_nan() { "NaN".into() }
    else if n.is_infinite() { if n < 0.0 { "-Infinity".into() } else { "Infinity".into() } }
    else { text(&json!(n)) }
}
/// deposits fmtDate: "Jan 2, 2026 3:04 AM"
fn nb4_dep_date(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date Invalid Date".into() };
    let (y, m, d, h, min, _) = ymd_hms(ms);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {d}, {y} {h12}:{min:02} {}", MON[(m - 1) as usize], if h < 12 { "AM" } else { "PM" })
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
/// JS String(v); ঘর না থাকলে "undefined", null হলে "null"
fn string_of(v: Option<&Value>) -> String {
    match v { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(x) => text(x) }
}
/// JS লেখার দৈর্ঘ্য (UTF-16 একক)
fn utf16_len(s: &str) -> usize { s.encode_utf16().count() }
fn nb4_char_at(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    units.get(n).map(|u| String::from_utf16_lossy(&[*u])).unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { crate::partials::render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }
    #[test]
    fn parity_night4_admin() {
        let out = r("admin-agent-detail", json!({"agent":{"id":3,"username":"a<x>","balance":1500.5,"is_blocked":false,"link":"L","userLink":"U"},"totals":{"fromAdmin":100,"toAdmin":50},"users":[{"id":7,"username":"u<x>","coins":10,"given":5,"taken":2,"is_banned":false}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("৳10.00") && out.contains("/admin/users/7") && out.contains("৳1,500.50"), "{out}");
        let out = r("admin-agent-detail", json!({"view":"balance","agent":{"id":3,"username":"a","balance":0,"is_blocked":true},"totals":{"fromAdmin":0,"toAdmin":0},"users":[]}));
        assert!(out.contains("/admin/agents/3/credit") && out.contains("/admin/agents/3/debit"), "{out}");
        let out = r("admin-analytics", json!({"query":{"from":"2026-01-01","to":"2026-01-31"},"data":{"realtime":{"active_now":4,"total_users":90,"bets_last_hour":7,"deposit_last_hour":1500},"depositWithdraw":{"total_deposit":9000,"deposit_count":9,"total_withdraw":3000,"withdraw_count":3,"pending_count":1},"betStats":{"total_staked":5000,"total_bets":20},"health":{"checks":{"queue":{"status":"ok"},"redis":{"status":"ok"},"database":{"status":"ok"},"uptime":{"message":"1d"}}},"apiUsage":{"total_requests":100,"error_requests":2,"avg_response_ms":12.6},"fraudStats":{"riskByLevel":{"high":1,"medium":2,"low":3},"avgOpenRiskScore":9},"recentActivity":[{"admin_username":"b<x>","action_type":"login","details":"d","created_at":"2026-01-02T03:04:05.000Z"}],"revenueTrend":[{"day":"2026-01-01","deposit":10,"withdraw":5}],"userGrowth":[{"day":"2026-01-01","new_users":2}]}}));
        assert!(out.contains("b&lt;x&gt;") && out.contains("status-ok") && out.contains("\"revenueLabels\"") && out.contains("13ms"), "{out}");
        let out = r("admin-bot-logs", json!({"logs":[{"ip":"1.2.3.4","username":"u<x>","user_id":7,"endpoint":"/login","risk_level":"high","signal_types":["bot"],"reason":"r<x>","blocked":true,"created_at":"2026-01-02T03:04:05.000Z"}],"filters":{"risk_level":"high"},"summary":{"last24h":5,"high24h":2,"blocked24h":1},"page":2,"totalPages":3}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("r&lt;x&gt;") && out.contains(">HIGH<") && out.contains("page=1&risk_level=high") && out.contains("Jan 2, 2026"), "{out}");
        let out = r("admin-deposits", json!({"pendingDeposits":[{"id":9,"user_id":7,"username":"u<x>","amount":1500,"method":"bkash","transaction_id":"T<x>","status":"pending","created_at":"2026-01-02T03:04:05.000Z"}],"recentDeposits":[{"id":8,"user_id":7,"username":"u","amount":500,"method":"nagad","transaction_id":"","status":"approved","created_at":"2026-01-02T03:04:05.000Z"}],"pendingCount":1,"pendingTotal":1500,"filterFrom":"","filterTo":""}));
        assert!(out.contains("data-deposit-approve=\"9\"") && out.contains("u&lt;x&gt;") && out.contains("T&lt;x&gt;") && out.contains("৳ 1,500") && out.contains("Jan 2, 2026 3:04 AM"), "{out}");
        let out = r("admin-popups", json!({"error":"e<x>","saved":false,"settings":{"enabled":true,"delaySeconds":1,"slideSeconds":5,"showIntervalHours":24,"autoAdvance":true,"autoClose":false,"shape":"auto","imageFit":"cover","position":"center","animation":"fade","maxWidthPx":400,"radiusPx":12,"borderWidthPx":1,"borderColor":"#fff","frameBg":"#000","overlayOpacity":0.5,"blurPx":2,"showCaption":true,"showDots":true,"showNav":true},"slides":[{"id":4,"active":true,"image_url":"/i.png","title_bn":"T<x>","title_en":"E","text_bn":"x","text_en":"y","link_url":"/go","duration_seconds":5,"starts_at":"2026-01-02T03:04:05.000Z","expires_at":null}],"ratios":{}}));
        assert!(out.contains("e&lt;x&gt;") && out.contains("T&lt;x&gt;") && out.contains("2026-01-02T09:04") && out.contains("selected"), "{out}");
        for p in ["admin/agent-detail", "admin/analytics", "admin/bot-logs", "admin/deposits", "admin/popups"] {
            assert!(crate::partials::name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}

}

pub(crate) mod night5 {
//! views_admin পেজ — native Rust rendering (আগে views/*.ejs ছিল)। partials::render থেকে ডাকা হয়।
use super::super::*;
use serde_json::{json, Value};
use std::path::Path;

#[inline(never)]
#[allow(unused_variables)]
pub(crate) fn page(root: &Path, name: &str, l: &Value, locals_json: &str, lang: &str, stamp: &str,
                     table: &Value, t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> Option<String> {
    let l = l.clone();
    Some(match name {
        "admin-audit-logs" => {

            let eh = |v: &Value| esc_html_q(v);
            let cat_label = |v: &Value| -> String { match v.as_str() {
                Some("auth") => "Auth".into(), Some("financial") => "Financial".into(),
                Some("settings") => "Settings".into(), Some("role") => "Role Change".into(),
                Some("security") => "Security".into(), Some("maintenance") => "Maintenance".into(),
                Some("backup") => "Backup".into(), Some("restore") => "Restore".into(),
                Some("cron") => "Cron".into(), Some("queue") => "Queue".into(),
                Some("cache") => "Cache".into(), Some("api") => "API".into(),
                Some("other") => "Other".into(), _ => text(v) } };
            let f = get(&l, "filters");
            let qs = f.as_object().map(|o| o.keys().map(|k| format!("{k}={}", encode_uri(&or(get(f, k), "")))).collect::<Vec<_>>().join("&")).unwrap_or_default();
            let rc = get(&l, "riskCounts");
            let rows = {
                let mut s = String::new();
                for row in get(&l, "logs").as_array().cloned().unwrap_or_default() {
                    let risk = or(get(&row, "risk_level"), "");
                    let risk_cls = match risk.as_str() { "critical" | "high" => "u-bg-danger-soft u-danger",
                        "medium" => "u-bg-warning-soft u-warning", _ => "u-bg-elevated u-text-2" };
                    let actor_cls = match get(&row, "actor_type").as_str() {
                        Some("admin") | Some("user") => "u-bg-brand-soft u-brand u-border-brand",
                        _ => "u-bg-subtle u-text-2 u-border" };
                    s += &format!("<tr class=\"align-top\" data-log-detail=\"{0}\"><td class=\"is-muted\">#{0}</td><td class=\"whitespace-nowrap is-muted is-nowrap\">{1}</td><td class=\"\"><span class=\"px-2 py-0.5 text-[10px] font-bold rounded border {2}\">{3}</span><div class=\"text-xs u-text-2 mt-1\">{4}</div></td><td class=\"u-strong\">{5}</td><td class=\"\"><span class=\"px-2 py-0.5 text-xs font-medium rounded u-bg-elevated u-text-2\">{6}</span></td><td class=\"\">{7}</td><td class=\"\"><span class=\"px-2.5 py-1 text-xs font-bold rounded-full {8}\">{9}</span></td><td class=\"font-mono is-muted u-mono\">{10}</td><td class=\"is-muted\">{11}</td></tr>",
                        string_of(row.get("id")),
                        if truthy(get(&row, "created_at")) { us_date(row.get("created_at"), true) } else { "-".into() },
                        actor_cls, eh(&json!(or(get(&row, "actor_type"), "").to_uppercase())),
                        eh(&json!(or(get(&row, "actor_username"), "-"))), eh(get(&row, "action")),
                        eh(&json!(cat_label(get(&row, "category")))),
                        if get(&row, "status").as_str() == Some("failure") {
                            "<span class=\"px-2 py-0.5 text-xs font-bold rounded u-bg-danger-soft u-danger border u-border-danger\">FAILURE</span>"
                        } else {
                            "<span class=\"px-2 py-0.5 text-xs font-bold rounded u-bg-success-soft u-success border u-border-success\">SUCCESS</span>"
                        },
                        risk_cls, eh(&json!(risk.to_uppercase())),
                        eh(&json!(or(get(&row, "ip_address"), "-"))), eh(&json!(or(get(&row, "location"), "-"))));
                }
                if s.is_empty() { format!("<tr><td colspan=\"9\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aal_no_logs")) } else { s }
            };
            let cat_rows = {
                let mut s = String::new();
                for c in get(&l, "categoryCounts").as_array().cloned().unwrap_or_default() {
                    s += &format!("<div class=\"flex justify-between text-sm py-1.5 border-b u-border\"><span class=\"u-text-2\">{}</span><span class=\"font-semibold u-text-1\">{}</span></div>",
                        eh(&json!(cat_label(get(&c, "category")))), string_of(c.get("count")));
                }
                if s.is_empty() { format!("<div class=\"text-xs u-text-2 py-2\">{}</div>", t("aal_no_data")) } else { s }
            };
            let category_options = get(&l, "categories").as_array().cloned().unwrap_or_default().iter().map(|c|
                format!("<option value=\"{0}\" {1}>{2}</option>", text(c),
                    if strict_eq(f.get("category"), Some(c)) { "selected" } else { "" }, cat_label(c))).collect::<String>();
            let risk_options = get(&l, "riskLevels").as_array().cloned().unwrap_or_default().iter().map(|r|
                format!("<option value=\"{0}\" {1}>{2}</option>", text(r),
                    if strict_eq(f.get("riskLevel"), Some(r)) { "selected" } else { "" }, text(r).to_uppercase())).collect::<String>();
            let page = js_num(l.get("page"));
            let total_pages = js_num(l.get("totalPages"));
            let body = { let mut out = String::new();
                out += "\n\n<div class=\"max-w-7xl mx-auto space-y-6\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(js_replace(&t("aal_subtitle"), "{n}", &or(get(&l, "total"), "0")));
                out += "</p>\n        </div>\n        <div class=\"flex gap-2\">\n            <a href=\"/admin/audit-logs/export.csv?";
                out += &(qs.clone());
                out += "\" class=\"ui-btn ui-btn--soft-success\"><i class=\"fas fa-file-csv mr-1\"></i>CSV</a>\n            <a href=\"/admin/audit-logs/export.xlsx?";
                out += &(qs.clone());
                out += "\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-file-excel mr-1\"></i>Excel</a>\n        </div>\n    </div>\n\n    <div class=\"grid grid-cols-2 md:grid-cols-4 gap-4\">\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_low_risk"));
                out += "</div><div class=\"text-2xl font-bold u-text-2 mt-1\">";
                out += &(or(get(rc, "low"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_medium_risk"));
                out += "</div><div class=\"text-2xl font-bold u-warning mt-1\">";
                out += &(or(get(rc, "medium"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_high_risk"));
                out += "</div><div class=\"text-2xl font-bold u-danger mt-1\">";
                out += &(or(get(rc, "high"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_critical"));
                out += "</div><div class=\"text-2xl font-bold u-danger mt-1\">";
                out += &(or(get(rc, "critical"), "0"));
                out += "</div></div>\n    </div>\n\n    <div class=\"grid grid-cols-1 lg:grid-cols-4 gap-6\">\n        <div class=\"ui-card lg:col-span-1 p-6 h-fit\">\n            <h3 class=\"font-semibold u-text-1 mb-2 text-sm\"><i class=\"fas fa-chart-simple u-brand mr-2\"></i>";
                out += &(t("ap5_category_breakdown"));
                out += "</h3>\n            ";
                out += &(cat_rows.clone());
                out += "\n        </div>\n\n        <div class=\"lg:col-span-3 space-y-4\">\n            <form method=\"GET\" action=\"/admin/audit-logs\" class=\"ui-card p-5 flex flex-wrap gap-3\">\n                <input type=\"text\" name=\"q\" value=\"";
                out += &(eh(get(f, "q")));
                out += "\" placeholder=\"";
                out += &(t("aal_search"));
                out += "\" class=\"ui-input flex-1 min-w-[200px]\">\n                <select name=\"actorType\" class=\"ui-select\">\n                    <option value=\"\">";
                out += &(t("aal_all_actor"));
                out += "</option>\n                    <option value=\"user\" ";
                out += &(if get(f, "actorType").as_str() == Some("user") { "selected".into() } else { String::new() });
                out += ">";
                out += &(t("ap5_user"));
                out += "</option>\n                    <option value=\"admin\" ";
                out += &(if get(f, "actorType").as_str() == Some("admin") { "selected".into() } else { String::new() });
                out += ">Admin</option>\n                    <option value=\"system\" ";
                out += &(if get(f, "actorType").as_str() == Some("system") { "selected".into() } else { String::new() });
                out += ">";
                out += &(t("ap5_system"));
                out += "</option>\n                </select>\n                <select name=\"category\" class=\"ui-select\">\n                    <option value=\"\">";
                out += &(t("aal_all_category"));
                out += "</option>\n                    ";
                out += &(category_options.clone());
                out += "\n                </select>\n                <select name=\"status\" class=\"ui-select\">\n                    <option value=\"\">";
                out += &(t("aal_all_status"));
                out += "</option>\n                    <option value=\"success\" ";
                out += &(if get(f, "status").as_str() == Some("success") { "selected".into() } else { String::new() });
                out += ">";
                out += &(t("ap5_success"));
                out += "</option>\n                    <option value=\"failure\" ";
                out += &(if get(f, "status").as_str() == Some("failure") { "selected".into() } else { String::new() });
                out += ">";
                out += &(t("ap5_failure"));
                out += "</option>\n                </select>\n                <select name=\"riskLevel\" class=\"ui-select\">\n                    <option value=\"\">";
                out += &(t("aal_all_risk"));
                out += "</option>\n                    ";
                out += &(risk_options.clone());
                out += "\n                </select>\n                <input type=\"text\" name=\"action\" value=\"";
                out += &(eh(get(f, "action")));
                out += "\" placeholder=\"";
                out += &(t("aal_action_type"));
                out += "\" class=\"ui-input w-40\">\n                <input type=\"date\" name=\"from\" value=\"";
                out += &(eh(&json!(or(get(f, "from"), ""))));
                out += "\" class=\"ui-input\">\n                <input type=\"date\" name=\"to\" value=\"";
                out += &(eh(&json!(or(get(f, "to"), ""))));
                out += "\" class=\"ui-input\">\n                <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("aal_filter"));
                out += "</button>\n                ";
                out += &(if ["q","actorType","category","status","riskLevel","action","from","to"].iter().any(|k| truthy(get(f, k))) { format!("<a href=\"/admin/audit-logs\" class=\"ui-btn ui-btn--secondary\">{}</a>", t("aal_reset")) } else { String::new() });
                out += "\n            </form>\n\n            <div class=\"ui-card overflow-x-auto\">\n                <table class=\"ui-table ui-table--cards\">\n                    <thead class=\"\">\n                        <tr>\n                            <th class=\"text-left is-muted\">ID</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_time"));
                out += "</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_actor"));
                out += "</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_action"));
                out += "</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_category"));
                out += "</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_status"));
                out += "</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_risk"));
                out += "</th>\n                            <th class=\"text-left is-muted\">IP</th>\n                            <th class=\"text-left is-muted\">";
                out += &(t("ap5_location"));
                out += "</th>\n                        </tr>\n                    </thead>\n                    <tbody class=\"divide-y u-divide\">";
                out += &(rows.clone());
                out += "</tbody>\n                </table>\n            </div>\n\n            <div class=\"flex justify-center gap-3\">\n                ";
                out += &(if page > 1.0 { format!("<a href=\"/admin/audit-logs?page={}&{qs}\" class=\"ui-btn ui-btn--secondary\">← {}</a>", num_str(page - 1.0), t("aal_prev_page")) } else { String::new() });
                out += "\n                <span class=\"px-4 py-2 text-sm u-text-2\">";
                out += &(js_replace(&js_replace(&t("aal_page_x_y"), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))));
                out += "</span>\n                ";
                out += &(if page < total_pages { format!("<a href=\"/admin/audit-logs?page={}&{qs}\" class=\"ui-btn ui-btn--secondary\">{} →</a>", num_str(page + 1.0), t("aal_next_page")) } else { String::new() });
                out += "\n            </div>\n        </div>\n    </div>\n</div>\n\n<!-- লগের বিস্তারিত — ডিজাইন সিস্টেমের মডাল (AdminUI.open/close) -->\n<div class=\"ui-modal-overlay\" id=\"auditLogModalOverlay\" data-ui-modal hidden>\n  <div class=\"ui-modal ui-modal--wide\" role=\"dialog\" aria-modal=\"true\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"auditLogModalTitle\">\n    <div class=\"ui-modal__head\">\n      <span class=\"ui-modal__icon\" aria-hidden=\"true\"><i class=\"fas fa-circle-info\"></i></span>\n      <div class=\"u-grow\"><h2 class=\"ui-modal__title\" id=\"auditLogModalTitle\">";
                out += &(t("aal_detail_title"));
                out += "</h2></div>\n      <button type=\"button\" class=\"ui-modal__close\" data-ui-modal-close aria-label=\"";
                out += &(t("aui_close"));
                out += "\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n    </div>\n    <div class=\"ui-modal__body\" id=\"auditLogModalBody\">";
                out += &(t("aal_loading"));
                out += "</div>\n  </div>\n</div>\n<script type=\"application/json\" id=\"audit-i18n\">";
                out += &(json_safe(json!({"loading": t("aal_loading"), "failed": t("aal_load_failed"), "details": t("aal_details")})));
                out += "</script>\n<script src=\"/js/views/admin-audit-logs.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "audit-logs", "title": t("ap5_audit_log_dashboard"), "active": "audit-logs", "body": body}));
            format!("\n{out}\n")
        }
        "admin-fraud-monitoring" => {

            let eh = |v: &Value| esc_html_q(v);
            let d = get(&l, "dashStats");
            let signal_label = |v: &Value| -> String { match v.as_str() {
                Some("shared_ip") => t("frm_shared_ip"), Some("shared_device") => t("frm_shared_device"),
                Some("shared_payment_account") => t("frm_shared_payment"),
                Some("rapid_registration") => t("frm_rapid_reg"), Some("rapid_transaction") => t("frm_rapid_txn"),
                Some("repeated_failed_login") => t("frm_failed_login"),
                Some("repeated_failed_login_severe") => t("frm_bruteforce"),
                Some("multiple_ip_change") => t("frm_multi_ip"), Some("multiple_device_change") => t("frm_multi_device"),
                Some("unusual_login") => t("frm_unusual_login"),
                Some("large_withdraw_new_device") => t("frm_large_withdraw"), _ => text(v) } };
            let signal_rows = {
                let mut s = String::new();
                for sig in get(d, "topSignals").as_array().cloned().unwrap_or_default() {
                    s += &format!("<div class=\"flex items-center gap-3 py-2\"><div class=\"w-40 text-xs u-text-2 flex-shrink-0 truncate\">{}</div><div class=\"flex-1 u-bg-elevated rounded-full h-2.5 overflow-hidden\"><div class=\"u-bg-danger-soft h-full rounded-full js1 u-danger\"></div></div><div class=\"w-8 text-xs font-semibold u-text-1 text-right\">{}</div></div>",
                        eh(&json!(signal_label(get(&sig, "type")))), string_of(sig.get("count")));
                }
                if s.is_empty() { format!("<div class=\"text-xs u-text-2 py-3 text-center\">{}</div>", t("frm_no_signal")) } else { s }
            };
            let user_rows = {
                let mut s = String::new();
                for u in get(d, "topUsers").as_array().cloned().unwrap_or_default() {
                    let score = js_num(u.get("max_score"));
                    let cls = if score >= 70.0 { "u-danger" } else if score >= 40.0 { "u-warning" } else { "u-text-2" };
                    let when = match date_ms(u.get("last_flag_at")) {
                        Some(ms) => { let (_, _, _, h, min, _) = ymd_hms(ms);
                            let h12 = if h % 12 == 0 { 12 } else { h % 12 };
                            format!("{}, {h12}:{min:02} {}", month_day(u.get("last_flag_at")), if h < 12 { "AM" } else { "PM" }) }
                        None => "Invalid Date".into() };
                    s += &format!("<tr class=\"\"><td class=\"\"><a href=\"/admin/users/{0}\" class=\"font-semibold u-brand hover:underline text-sm\">{1}</a></td><td class=\"font-mono {2} u-mono u-strong\">{3}</td><td class=\"is-muted\">{4}</td><td class=\"is-muted\">{5}</td><td class=\"text-center is-center\"><a href=\"/admin/fraud-logs?user_id={0}\" class=\"text-xs u-brand hover:underline\">{6}</a></td></tr>",
                        string_of(u.get("user_id")),
                        eh(&json!(or(get(&u, "username"), &format!("#{}", string_of(u.get("user_id")))))),
                        cls, string_of(u.get("max_score")), string_of(u.get("flag_count")), when, t("afm_view_flags"));
                }
                if s.is_empty() { format!("<tr><td colspan=\"5\" class=\"text-center is-center is-muted\">{}</td></tr>", t("frm_no_open_flags")) } else { s }
            };
            let trend_bars = {
                let trend = get(d, "trend").as_array().cloned().unwrap_or_default();
                let max_count = trend.iter().map(|p| js_num(p.get("count"))).fold(1.0f64, f64::max);
                let mut s = String::new();
                for point in &trend {
                    let count = js_num(point.get("count"));
                    let _h = (4.0f64).max(((count / max_count) * 80.0).round());
                    let label = month_day(point.get("day"));
                    s += &format!("<div class=\"flex flex-col items-center gap-1 flex-1\"><div class=\"text-[10px] u-text-2\">{0}</div><div class=\"w-full u-bg-danger-soft rounded-t-md js2 u-danger\" title=\"{1}: {0}\"></div><div class=\"text-[9px] u-text-2 rotate-0\">{1}</div></div>",
                        string_of(point.get("count")), label);
                }
                if s.is_empty() { format!("<div class=\"text-xs u-text-2 py-8 text-center w-full\">{}</div>", t("frm_no_flags_14d")) } else { s }
            };
            let risk = get(d, "riskByLevel");
            let status_counts = get(d, "statusCounts");
            let num_or0 = |v: &Value| if truthy(v) { js_num(Some(v)) } else { 0.0 };
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto space-y-6\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(t("frm_subtitle"));
                out += "</p>\n        </div>\n        <a href=\"/admin/fraud-logs\" class=\"ui-btn ui-btn--secondary\">\n            <i class=\"fas fa-list mr-1\"></i> ";
                out += &(t("frm_all_flags"));
                out += "\n        </a>\n    </div>\n\n    <!-- Stat Cards -->\n    <div class=\"grid grid-cols-2 lg:grid-cols-5 gap-4\">\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_high_risk_open"));
                out += "</div><div class=\"text-2xl font-bold u-danger mt-1\">";
                out += &(or(get(risk, "high"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_medium_risk_open"));
                out += "</div><div class=\"text-2xl font-bold u-warning mt-1\">";
                out += &(or(get(risk, "medium"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_low_risk_open"));
                out += "</div><div class=\"text-2xl font-bold u-text-2 mt-1\">";
                out += &(or(get(risk, "low"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_avg_risk_score_open"));
                out += "</div><div class=\"text-2xl font-bold u-text-1 mt-1\">";
                out += &(or(get(d, "avgOpenRiskScore"), "0"));
                out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
                out += &(t("ap5_reviewed_dismissed"));
                out += "</div><div class=\"text-2xl font-bold u-success mt-1\">";
                out += &(num_str(num_or0(get(status_counts, "reviewed")) + num_or0(get(status_counts, "dismissed"))));
                out += "</div></div>\n    </div>\n\n    <div class=\"grid grid-cols-1 lg:grid-cols-2 gap-6\">\n        <!-- Trend Chart (last 14 days) -->\n        <div class=\"ui-card p-6\">\n            <h3 class=\"font-semibold u-text-1 mb-4 text-sm\"><i class=\"fas fa-chart-column u-danger mr-2\"></i>";
                out += &(t("frm_trend"));
                out += "</h3>\n            <div class=\"flex items-end gap-1.5 h-32\">";
                out += &(trend_bars.clone());
                out += "</div>\n        </div>\n\n        <!-- Top Signal Types -->\n        <div class=\"ui-card p-6\">\n            <h3 class=\"font-semibold u-text-1 mb-2 text-sm\"><i class=\"fas fa-radar u-danger mr-2\"></i>";
                out += &(t("frm_top_patterns"));
                out += "</h3>\n            ";
                out += &(signal_rows.clone());
                out += "\n        </div>\n    </div>\n\n    <!-- Top Flagged Users -->\n    <div class=\"ui-card overflow-x-auto\">\n        <div class=\"px-6 py-4 border-b u-border\">\n            <h3 class=\"font-semibold u-text-1 text-sm\"><i class=\"fas fa-user-shield u-danger mr-2\"></i>";
                out += &(t("frm_riskiest_users"));
                out += "</h3>\n        </div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_user"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_max_score"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_flags"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_last_flagged"));
                out += "</th>\n                    <th class=\"text-center is-center is-muted\">";
                out += &(t("ap5_action"));
                out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
                out += &(user_rows.clone());
                out += "</tbody>\n        </table>\n    </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "fraud-monitoring", "title": t("ap5_fraud_monitoring_dashboard"), "active": "fraud-monitoring", "body": body}));
            format!("\n{out}\n")
        }
        "admin-password-resets" => {

            let eh = |v: &Value| esc_html_q(v);
            let fmt_date = |v: &Value| -> String {
                if !truthy(v) { return "-".into(); }
                match date_ms(Some(v)) { Some(ms) => { let (_, m, d, h, min, _) = ymd_hms(ms + 6 * 3_600_000);
                    const MON: [&str; 12] = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
                    format!("{d:02} {}, {h:02}:{min:02}", MON[(m - 1) as usize]) }
                    None => "Invalid Date".into() } };
            let minutes_left = |v: &Value| -> String {
                let ms = date_ms(Some(v)).map(|x| x as f64).unwrap_or(f64::NAN);
                num_str(((ms - now_ms()) / 60000.0).round().max(0.0)) };
            let csrf = eh(&json!(or(get(&l, "csrfToken"), "")));
            let can_edit = truthy(get(&l, "canEdit"));
            let can_reveal = truthy(get(&l, "canReveal"));
            let f = get(&l, "filters");
            let list = {
                let mut s = String::new();
                for r in get(&l, "rows").as_array().cloned().unwrap_or_default() {
                    let (badge_cls, badge_label) = match get(&r, "status").as_str() {
                        Some("pending") => ("u-bg-warning-soft u-warning", t("admin_pwr_st_pending")),
                        Some("used") => ("u-bg-success-soft u-success", t("admin_pwr_st_used")),
                        Some("locked") => ("u-bg-danger-soft u-danger", t("admin_pwr_st_locked")),
                        Some("cancelled") => ("u-bg-elevated u-text-2", t("admin_pwr_st_cancelled")),
                        _ => ("u-bg-elevated u-text-2", t("admin_pwr_st_expired")) };
                    let mut parts: Vec<String> = Vec::new();
                    if truthy(get(&r, "phone")) { parts.push(format!("📱 {}", eh(get(&r, "phone")))); }
                    if truthy(get(&r, "email")) { parts.push(format!("✉️ {}", eh(get(&r, "email")))); }
                    let contact = if parts.is_empty() { String::new() }
                        else { format!("<div class=\"text-xs u-text-2 mt-1\">{}</div>", parts.join(" · ")) };
                    let timing = if get(&r, "status").as_str() == Some("pending") {
                        format!("<span class=\"font-semibold u-warning\">{}</span>",
                            js_replace(&t("admin_pwr_min_left"), "{n}", &minutes_left(get(&r, "expires_at"))))
                    } else if truthy(get(&r, "used_at")) {
                        format!("{} {}", t("admin_pwr_used_at"), fmt_date(get(&r, "used_at")))
                    } else if truthy(get(&r, "cancelled_at")) {
                        format!("{} {}{}", t("admin_pwr_cancelled_at"), fmt_date(get(&r, "cancelled_at")),
                            if truthy(get(&r, "cancelled_by_name")) {
                                format!(" ({})", eh(get(&r, "cancelled_by_name"))) } else { String::new() })
                    } else { "-".into() };
                    let seen = if truthy(get(&r, "revealed_at")) {
                        format!("{}<div class=\"text-xs u-text-2\">{}</div>",
                            eh(&json!(or(get(&r, "revealed_by_name"), "-"))), fmt_date(get(&r, "revealed_at")))
                    } else { format!("<span class=\"text-xs u-text-2\">{}</span>", t("admin_pwr_not_viewed")) };
                    let actions = if get(&r, "status").as_str() != Some("pending") || !(can_edit || can_reveal) {
                        "<span class=\"text-xs u-text-2\">-</span>".to_string()
                    } else {
                        format!("<div class=\"flex flex-wrap gap-2\">{}{}</div>",
                            if can_reveal { format!("<form method=\"POST\" action=\"/admin/password-resets/{}/reveal\"><input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\"><button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--sm\">{}</button></form>",
                                string_of(r.get("id")), t("admin_pwr_reveal")) } else { String::new() },
                            if can_edit { format!("<form method=\"POST\" action=\"/admin/password-resets/{}/cancel\"><input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\"><button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button></form>",
                                string_of(r.get("id")), t("admin_pwr_cancel")) } else { String::new() })
                    };
                    s += &format!("<tr class=\"align-top\"><td class=\"\"><a href=\"/admin/users/{0}\" class=\"font-semibold u-brand hover:underline\">{1}</a> <span class=\"u-text-2\">(#{0})</span>{2}{3}</td><td class=\"is-muted\">{4}<div class=\"font-mono u-text-2 mt-1\">{5}</div></td><td class=\"\"><span class=\"px-2.5 py-1 text-xs font-bold rounded-full {6}\">{7}</span>{8}</td><td class=\"\">{9}</td><td class=\"\">{10}</td><td class=\"\">{11}</td></tr>",
                        string_of(r.get("user_id")), eh(get(&r, "username")), contact,
                        if truthy(get(&r, "user_note")) {
                            format!("<div class=\"mt-2 max-w-xs u-r-ctl u-bg-warning-soft u-warning text-xs px-3 py-2 whitespace-pre-line\">💬 <b>{}</b>\n{}</div>",
                                eh(&json!(t("admin_pwr_user_msg"))), eh(get(&r, "user_note"))) } else { String::new() },
                        fmt_date(get(&r, "created_at")), eh(&json!(or(get(&r, "requested_ip"), ""))),
                        badge_cls, badge_label,
                        if truthy(get(&r, "attempts")) {
                            format!("<div class=\"text-xs u-danger mt-1\">{} {}</div>", t("admin_pwr_wrong_attempts"), string_of(r.get("attempts"))) } else { String::new() },
                        timing, seen, actions);
                }
                if s.is_empty() { format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("admin_pwr_empty")) } else { s }
            };
            let revealed = get(&l, "revealed");
            let send_row = if !truthy(revealed) { String::new() }
                else if truthy(get(revealed, "waUrl")) || truthy(get(revealed, "smsUrl")) {
                    format!("<div class=\"mt-4 pt-4 border-t u-border\"><div class=\"text-sm u-text-2 mb-3\">{}</div><div class=\"flex flex-wrap gap-2\">{}{}</div></div>",
                        eh(&json!(js_replace(&t("admin_pwr_send_to"), "{phone}", &or(get(revealed, "phone"), "")))),
                        if truthy(get(revealed, "waUrl")) { format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\" class=\"ui-btn ui-btn--soft-success\"><i class=\"fab fa-whatsapp mr-1\"></i>{}</a>",
                            eh(get(revealed, "waUrl")), eh(&json!(t("admin_pwr_send_wa")))) } else { String::new() },
                        if truthy(get(revealed, "smsUrl")) { format!("<a href=\"{}\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-comment-sms mr-1\"></i>{}</a>",
                            eh(get(revealed, "smsUrl")), eh(&json!(t("admin_pwr_send_sms")))) } else { String::new() })
                } else { format!("<div class=\"mt-4 pt-4 border-t u-border text-sm u-warning\">{}</div>", eh(&json!(t("admin_pwr_no_phone")))) };
            let ss = get(&l, "supportSettings");
            let support_box = if !truthy(get(&l, "canEditSettings")) { String::new() } else {
                let open = if (!truthy(get(ss, "support_telegram_url")) && !truthy(get(ss, "support_whatsapp"))
                    && !truthy(get(ss, "support_messenger")) && !truthy(get(ss, "support_phone")))
                    || truthy(get(&l, "supportError")) { "open" } else { "" };
                format!("\n    <details class=\"ui-card p-5 mb-6\" {open}>\n        <summary class=\"font-semibold u-text-1 cursor-pointer\">📞 {}</summary>\n        <p class=\"text-sm u-text-2 mt-2\">{}</p>\n        {}\n        {}\n        <form method=\"POST\" action=\"/admin/password-resets/support\" class=\"grid md:grid-cols-2 gap-3 mt-4\">\n            <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n            <label class=\"text-sm u-text-2\">{}\n                <input type=\"text\" name=\"support_telegram_url\" value=\"{}\" class=\"ui-input mt-1 w-full\"></label>\n            <label class=\"text-sm u-text-2\">{}\n                <input type=\"text\" name=\"support_whatsapp\" value=\"{}\" class=\"ui-input mt-1 w-full\"></label>\n            <label class=\"text-sm u-text-2\">{}\n                <input type=\"text\" name=\"support_messenger\" value=\"{}\" class=\"ui-input mt-1 w-full\"></label>\n            <label class=\"text-sm u-text-2\">{}\n                <input type=\"text\" name=\"support_phone\" value=\"{}\" class=\"ui-input mt-1 w-full\"></label>\n            <div class=\"md:col-span-2\"><button type=\"submit\" class=\"ui-btn ui-btn--primary\">{}</button></div>\n        </form>\n    </details>",
                    eh(&json!(t("admin_pwr_support_title"))), eh(&json!(t("admin_pwr_support_hint"))),
                    if truthy(get(&l, "supportSaved")) { format!("<div class=\"u-bg-success-soft u-success u-r-card px-4 py-2 mt-3 text-sm\">{}</div>", eh(&json!(t("admin_pwr_support_saved")))) } else { String::new() },
                    if truthy(get(&l, "supportError")) { format!("<div class=\"u-bg-danger-soft u-danger u-r-card px-4 py-2 mt-3 text-sm\">{}</div>", eh(&json!(t("admin_pwr_support_invalid")))) } else { String::new() },
                    eh(&json!(t("admin_pwr_support_tg"))), eh(&json!(or(get(ss, "support_telegram_url"), ""))),
                    eh(&json!(t("admin_pwr_support_wa"))), eh(&json!(or(get(ss, "support_whatsapp"), ""))),
                    eh(&json!(t("admin_pwr_support_ms"))), eh(&json!(or(get(ss, "support_messenger"), ""))),
                    eh(&json!(t("admin_pwr_support_ph"))), eh(&json!(or(get(ss, "support_phone"), ""))),
                    eh(&json!(t("admin_pwr_support_save")))) };
            let reveal_box = if truthy(revealed) {
                format!("\n    <div class=\"ui-card p-6 mb-6\">\n        <div class=\"text-sm u-text-2\">{}</div>\n        <div class=\"font-mono text-4xl font-bold tracking-widest u-text-1 my-3 select-all\">{}</div>\n        <div class=\"text-sm u-text-2\">{}</div>\n        <div class=\"text-xs u-danger mt-3\">{}</div>\n        {send_row}\n    </div>",
                    js_replace(&t("admin_pwr_code_for"), "{user}",
                        &format!("<b class=\"u-text-1\">{}</b>", eh(get(revealed, "username")))),
                    eh(get(revealed, "code")),
                    js_replace(&t("admin_pwr_code_valid"), "{n}", &minutes_left(get(revealed, "expiresAt"))),
                    t("admin_pwr_code_warn"))
            } else { String::new() };
            let err_box = if truthy(get(&l, "actionError")) {
                let msg = match get(&l, "actionError").as_str() {
                    Some("not_pending") => t("admin_pwr_err_not_pending"),
                    Some("same_staff") => t("admin_reset_same_staff"),
                    _ => t("admin_pwr_err_failed") };
                format!("<div class=\"u-bg-danger-soft u-danger u-r-card px-5 py-3 mb-6 text-sm\">{msg}</div>")
            } else { String::new() };
            let tab = |key: &str, label: String| -> String {
                let on = or(get(f, "status"), "pending") == key;
                format!("<a href=\"/admin/password-resets?status={key}\" class=\"px-4 py-2 u-r-card text-sm font-semibold {}\">{label}</a>",
                    if on { "u-bg-brand-grad u-on-brand" } else { "u-bg-card border u-border u-text-2" }) };
            let page = js_num(l.get("page"));
            let total_pages = js_num(l.get("totalPages"));
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(eh(&json!(js_replace(&js_replace(&t("admin_pwr_subtitle"), "{ttl}", &string_of(l.get("ttlMinutes"))), "{n}", &or(get(&l, "total"), "0")))));
                out += "</p>\n        </div>\n    </div>\n    ";
                out += &(err_box.clone());
                out += "\n    ";
                out += &(reveal_box.clone());
                out += "\n    ";
                out += &(support_box.clone());
                out += "\n    <div class=\"flex flex-wrap gap-2 mb-4\">\n        ";
                out += &(tab("pending", t("admin_pwr_st_pending")));
                out += &(tab("used", t("admin_pwr_st_used")));
                out += &(tab("expired", t("admin_pwr_st_expired")));
                out += &(tab("locked", t("admin_pwr_tab_locked")));
                out += &(tab("cancelled", t("admin_pwr_st_cancelled")));
                out += &(tab("all", t("admin_pwr_tab_all")));
                out += "\n    </div>\n    <form method=\"GET\" action=\"/admin/password-resets\" class=\"flex flex-wrap gap-3 mb-6\">\n        <input type=\"hidden\" name=\"status\" value=\"";
                out += &(eh(&json!(or(get(f, "status"), "pending"))));
                out += "\">\n        <input type=\"text\" name=\"q\" value=\"";
                out += &(eh(&json!(or(get(f, "q"), ""))));
                out += "\" placeholder=\"";
                out += &(eh(&json!(t("admin_pwr_search"))));
                out += "\"\n               class=\"ui-input flex-1 min-w-[220px]\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("ash_filter"));
                out += "</button>\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_user"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_requested"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_status"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_expiry"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_code_viewed_by"));
                out += "</th>\n                    <th class=\"text-left is-muted\">";
                out += &(t("ap5_action"));
                out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
                out += &(list.clone());
                out += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3 mt-6\">\n        ";
                out += &(if page > 1.0 { format!("<a href=\"/admin/password-resets?page={}&status={}&q={}\" class=\"ui-btn ui-btn--secondary\">← {}</a>", num_str(page - 1.0), encode_uri(&or(get(f, "status"), "")), encode_uri(&or(get(f, "q"), "")), t("ash_prev_page")) } else { String::new() });
                out += "\n        <span class=\"px-4 py-2 text-sm u-text-2\">";
                out += &(js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &string_of(l.get("page"))), "{pages}", &string_of(l.get("totalPages"))));
                out += "</span>\n        ";
                out += &(if page < total_pages { format!("<a href=\"/admin/password-resets?page={}&status={}&q={}\" class=\"ui-btn ui-btn--secondary\">{} →</a>", num_str(page + 1.0), encode_uri(&or(get(f, "status"), "")), encode_uri(&or(get(f, "q"), "")), t("ash_next_page")) } else { String::new() });
                out += "\n    </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "password-resets", "title": t("ap5_password_resets"), "active": "password-resets", "body": body}));
            format!("\n{out}\n")
        }
        "admin-security-overview" => {

            let eh = |v: &Value| esc_html_q(v);
            let s = get(&l, "stats");
            let num_or0 = |v: &Value| if truthy(v) { js_num(Some(v)) } else { 0.0 };
            let email_not_verified = (num_or0(get(s, "emailUsers")) - num_or0(get(s, "emailVerified"))).max(0.0);
            let pin_not_configured = (num_or0(get(s, "totalUsers")) - num_or0(get(s, "pinConfigured"))).max(0.0);
            let rows = {
                let mut out_s = String::new();
                for row in get(&l, "recentLogs").as_array().cloned().unwrap_or_default() {
                    let cls = match get(&row, "action_type").as_str() {
                        Some("PASSWORD_CHANGED") | Some("EMAIL_VERIFICATION_RESEND") | Some("EMAIL_VERIFICATION_SENT") => "u-bg-brand-soft u-brand",
                        Some("WITHDRAW_PIN_CREATED") | Some("EMAIL_VERIFIED") | Some("2FA_ENABLED") => "u-bg-success-soft u-success",
                        Some("WITHDRAW_PIN_CHANGED") | Some("NEW_DEVICE_LOGIN") => "u-bg-warning-soft u-warning",
                        Some("WITHDRAW_PIN_RESET") | Some("2FA_DISABLED") => "u-bg-danger-soft u-danger",
                        _ => "u-bg-elevated u-text-2" };
                    out_s += &format!("<tr class=\"align-top\"><td class=\"u-strong\">{}{}</td><td class=\"\"><span class=\"px-2.5 py-1 text-xs font-bold rounded-full {cls}\">{}</span></td><td class=\"max-w-md is-muted\">{}</td><td class=\"font-mono is-muted u-mono\">{}</td><td class=\"is-muted\">{}</td></tr>",
                        if truthy(get(&row, "admin_username")) { format!("@{}", eh(get(&row, "admin_username"))) } else { "system".into() },
                        if truthy(get(&row, "admin_id")) { format!(" <span class=\"u-text-2\">(#{})</span>", string_of(row.get("admin_id"))) } else { String::new() },
                        eh(get(&row, "action_type")), eh(&json!(or(get(&row, "details"), ""))),
                        eh(&json!(or(get(&row, "ip_address"), "-"))), us_date(row.get("created_at"), false));
                }
                if out_s.is_empty() { format!("<tr><td colspan=\"5\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aso_no_activity")) } else { out_s }
            };
            let stat_card = |icon: &str, label: String, value: String, sub: String, tone: &str| -> String {
                let tone_cls = match tone { "emerald" => "u-success u-bg-success-soft",
                    "amber" => "u-warning u-bg-warning-soft", "red" => "u-danger u-bg-danger-soft",
                    _ => "u-brand u-bg-brand-soft" };
                format!("<div class=\"ui-card ui-kpi u-bg-card u-r-card border u-border p-5\"><div class=\"flex items-center justify-between mb-3\"><div class=\"w-10 h-10 u-r-card flex items-center justify-center {tone_cls}\"><i class=\"fas {icon}\"></i></div></div><p class=\"text-xs u-text-2\">{label}</p><p class=\"text-2xl font-bold u-text-1 mt-1\">{value}</p>{}</div>",
                    if sub.is_empty() { String::new() } else { format!("<p class=\"text-xs u-text-2 mt-1\">{sub}</p>") }) };
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(t("aso_subtitle"));
                out += "</p>\n        </div>\n        <a href=\"/admin/activity\" class=\"ui-btn ui-btn--secondary\">\n            <i class=\"fas fa-list mr-1\"></i> ";
                out += &(t("aso_full_log"));
                out += "\n        </a>\n    </div>\n\n    <!-- Overview Stat Cards -->\n    <div class=\"grid grid-cols-2 lg:grid-cols-4 gap-4 mb-8\">\n        ";
                out += &(stat_card("fa-users", t("ap5_total_users"), locale_num(Some(&json!(num_or0(get(s, "totalUsers")))), true), String::new(), "blue"));
                out += "\n        ";
                out += &(stat_card("fa-envelope-circle-check", t("ap5_email_verified"), locale_num(Some(&json!(num_or0(get(s, "emailVerified")))), true), format!("{} not verified", num_str(email_not_verified)), if email_not_verified > 0.0 { "amber" } else { "emerald" }));
                out += "\n        ";
                out += &(stat_card("fa-shield-halved", t("ap5_withdraw_pin_configured"), locale_num(Some(&json!(num_or0(get(s, "pinConfigured")))), true), format!("{} not configured{}", num_str(pin_not_configured), if truthy(get(s, "pinLocked")) { format!(" · {} locked", string_of(s.get("pinLocked"))) } else { String::new() }), if num_or0(get(s, "pinLocked")) > 0.0 { "red" } else { "blue" }));
                out += "\n        ";
                out += &(stat_card("fa-mobile-screen-button", t("ap5_active_sessions"), locale_num(Some(&json!(num_or0(get(s, "activeSessions")))), true), format!("{} new devices (7d)", or(get(s, "newDeviceLogins7d"), "0")), "blue"));
                out += "\n    </div>\n\n    <!-- Recent Security Activity -->\n    <div class=\"ui-card overflow-x-auto\">\n        <div class=\"px-6 py-4 border-b u-border flex items-center justify-between\">\n            <h3 class=\"font-semibold u-text-1\">";
                out += &(t("aso_recent"));
                out += "</h3>\n            <span class=\"text-xs u-text-2\">";
                out += &(t("aso_last_25"));
                out += "</span>\n        </div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted u-strong\">";
                out += &(t("ap5_user"));
                out += "</th>\n                    <th class=\"text-left is-muted u-strong\">";
                out += &(t("ap5_action"));
                out += "</th>\n                    <th class=\"text-left is-muted u-strong\">";
                out += &(t("ap5_details"));
                out += "</th>\n                    <th class=\"text-left is-muted u-strong\">IP</th>\n                    <th class=\"text-left is-muted u-strong\">";
                out += &(t("ap5_time"));
                out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">\n                ";
                out += &(rows.clone());
                out += "\n            </tbody>\n        </table>\n    </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "security-overview", "title": t("ap5_security_overview"), "active": "security-overview", "body": body}));
            format!("\n{out}\n")
        }
        "admin-system-diagnostics" => {

            let eh = |v: &Value| if v.is_null() { String::new() } else { text(v).replace('\'', "&#39;") };
            let en = get(&l, "lang").as_str() == Some("en");
            let data = if truthy(get(&l, "result")) { get(&l, "result") } else { get(&l, "diagnostics") };
            let has_data = truthy(data);
            let err_msg = get(&l, "error");
            let checks = get(data, "checks");
            let status_color = |st: &Value| -> (&'static str, &'static str) { match st.as_str() {
                Some("healthy") => ("u-bg-success-soft u-success", "fa-circle-check"),
                Some("warning") => ("u-bg-warning-soft u-warning", "fa-triangle-exclamation"),
                _ => ("u-bg-danger-soft u-danger", "fa-circle-xmark") } };
            let status_label = |st: &Value| -> &'static str { match st.as_str() {
                Some("healthy") => "Healthy", Some("warning") => "Warning", _ => "Error" } };
            let service_card = |label: &str, icon: &str, c: &Value| -> String {
                let (status, message): (Value, Value) = if truthy(c) {
                    (get(c, "status").clone(), get(c, "message").clone())
                } else { (json!("error"), json!(t("asd_no_data"))) };
                let (badge, col_icon) = status_color(&status);
                let extra = if get(c, "usedPercent").is_number() {
                    format!("<div class=\"mt-3 w-full u-bg-elevated rounded-full h-2 overflow-hidden\"><div class=\"h-2 rounded-full {badge} js1\"></div></div>")
                } else { String::new() };
                format!("<div class=\"ui-card p-5\"><div class=\"flex items-center justify-between mb-3\"><div class=\"flex items-center gap-2.5\"><div class=\"w-10 h-10 u-r-card u-bg-subtle flex items-center justify-center u-text-2\"><i class=\"fas {icon}\"></i></div><div><p class=\"text-sm font-bold u-text-1\">{label}</p>{}</div></div><span class=\"px-2.5 py-1 text-[11px] font-bold rounded-full {badge}\"><i class=\"fas {col_icon}\"></i> {}</span></div><p class=\"text-xs u-text-2 leading-relaxed\">{}</p>{extra}</div>",
                    if get(c, "responseTimeMs").is_number() {
                        format!("<p class=\"text-[11px] u-text-2\">{}ms</p>", string_of(c.get("responseTimeMs"))) } else { String::new() },
                    status_label(&status), eh(&json!(or(&message, "")))) };
            let overall = status_color(get(data, "overall"));
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-6xl mx-auto space-y-6\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <h2 class=\"text-2xl font-semibold u-text-1\">";
                out += &(t("ap5_server_health"));
                out += "</h2>\n            <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(t("asd_subtitle"));
                out += "</p>\n        </div>\n        <div class=\"flex items-center gap-3 flex-wrap\">\n            ";
                out += &(if has_data { format!("<span class=\"px-4 py-2 u-r-card text-sm font-bold {}\"><i class=\"fas {}\"></i> {} {}</span>", overall.0, overall.1, t("ap5_overall"), status_label(get(data, "overall"))) } else { String::new() });
                out += "\n            <a href=\"/admin/system-diagnostics\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-rotate-right\"></i> ";
                out += &(t("asd_refresh"));
                out += "</a>\n            <a href=\"/health\" target=\"_blank\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-arrow-up-right-from-square\"></i> /health JSON</a>\n        </div>\n    </div>\n\n    ";
                out += &(if truthy(err_msg) { format!("<div class=\"u-bg-danger-soft border u-border-danger u-danger px-5 py-4 u-r-card text-sm\">❌ {}</div>", eh(err_msg)) } else { String::new() });
                out += "\n\n    <div class=\"grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5\">\n        ";
                out += &(service_card("PostgreSQL", "fa-database", get(checks, "database")));
                out += "\n        ";
                out += &(service_card("Redis Cache", "fa-bolt", get(checks, "redis")));
                out += "\n        ";
                out += &(service_card("Background Queue", "fa-list-check", get(checks, "queue")));
                out += "\n        ";
                out += &(service_card("Email (SMTP)", "fa-envelope", get(checks, "email")));
                out += "\n        ";
                out += &(service_card("Disk Space", "fa-hard-drive", get(checks, "disk")));
                out += "\n        ";
                out += &(service_card("Memory Usage", "fa-memory", get(checks, "memory")));
                out += "\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <div class=\"flex items-center gap-2.5 mb-2\">\n            <div class=\"w-10 h-10 u-r-card u-bg-subtle flex items-center justify-center u-text-2\"><i class=\"fas fa-clock\"></i></div>\n            <p class=\"text-sm font-bold u-text-1\">";
                out += &(t("ap5_uptime"));
                out += "</p>\n        </div>\n        <p class=\"text-lg font-mono u-text-1\">";
                out += &(eh(&json!(or(get(get(checks, "uptime"), "message"), "—"))));
                out += "</p>\n        <p class=\"text-xs u-text-2 mt-1\">";
                out += &(t("asd_started_at"));
                out += " ";
                out += &(if truthy(get(get(checks, "uptime"), "startedAt")) { locale_date(get(checks, "uptime").get("startedAt"), en) } else { "—".into() });
                out += "</p>\n    </div>\n\n    <p class=\"text-xs u-text-2 text-center\">";
                out += &(t("asd_last_check"));
                out += " ";
                out += &(if has_data && truthy(get(data, "timestamp")) { locale_date(data.get("timestamp"), en) } else { "—".into() });
                out += "</p>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "system-diagnostics", "title": t("ap5_server_health"), "active": "system-diagnostics", "body": body}));
            format!("\n{out}\n")
        }
        "admin-telegram" => {

            let eh = |v: &Value| esc_html_q(v);
            let st = get(&l, "status");
            let cats = get(st, "categories");
            let status_badge = if truthy(get(st, "active")) {
                format!("<span class=\"px-4 py-2 u-r-card text-sm font-semibold u-bg-success-soft u-success\"><i class=\"fas fa-circle-check\"></i> {}</span>", t("tg_active"))
            } else if truthy(get(st, "enabled")) {
                format!("<span class=\"px-4 py-2 u-r-card text-sm font-semibold u-bg-warning-soft u-warning\"><i class=\"fas fa-triangle-exclamation\"></i> {}</span>", t("tg_not_configured"))
            } else {
                format!("<span class=\"px-4 py-2 u-r-card text-sm font-semibold u-bg-elevated u-text-2\"><i class=\"fas fa-circle-pause\"></i> {}</span>", t("tg_off")) };
            let source_tag = |src: &Value| -> String { match src.as_str() {
                Some("database") => format!("<span class=\"ui-badge ui-badge--brand\">{}</span>", t("tg_src_admin")),
                Some("env") => format!("<span class=\"ui-badge ui-badge--neutral\">{}</span>", t("tg_src_env")),
                _ => format!("<span class=\"ui-badge ui-badge--danger\">{}</span>", t("tg_not_set")) } };
            let category_rows = {
                let mut s = String::new();
                for key in get(&l, "categories").as_array().cloned().unwrap_or_default() {
                    let k = text(&key);
                    s += &format!("<label class=\"flex items-center gap-3 py-2.5 border-b u-border last:border-0\"><input type=\"checkbox\" name=\"categories[{k}]\" value=\"true\" {} class=\"w-5 h-5\"><span class=\"text-sm font-medium u-text-1 flex-1\">{}</span><button type=\"button\" data-send-test=\"{}\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button></label>",
                        if get(cats, &k) != &json!(false) { "checked" } else { "" },
                        eh(&json!(or(get(get(&l, "categoryLabels"), &k), &k))), eh(&key), t("tg_send_test"));
                }
                s
            };
            let last_test = if truthy(get(st, "lastTestAt")) {
                let ok = get(st, "lastTestStatus").as_str() == Some("success");
                format!("<p class=\"text-xs mt-2 {}\"><i class=\"fas {}\"></i> {}{}{}{}</p>",
                    if ok { "u-success" } else { "u-danger" },
                    if ok { "fa-check" } else { "fa-xmark" }, t("tg_last_test"),
                    eh(&json!(gb_datetime(st.get("lastTestAt")))),
                    if truthy(get(st, "lastTestBot")) { format!(" — {}", eh(get(st, "lastTestBot"))) } else { String::new() },
                    if !ok && truthy(get(st, "lastTestError")) { format!("<br>{}", eh(get(st, "lastTestError"))) } else { String::new() })
            } else { format!("<p class=\"text-xs u-text-2 mt-2\">{}</p>", t("tg_no_test_yet")) };
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-4xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(t("tg_subtitle"));
                out += "</p>\n        </div>\n        ";
                out += &(status_badge.clone());
                out += "\n    </div>\n\n    ";
                out += &(if truthy(get(&l, "saved")) { format!("<div class=\"mb-5 px-5 py-3 u-r-card u-bg-success-soft u-success text-sm font-semibold\"><i class=\"fas fa-check-circle\"></i> {}</div>", t("tg_saved")) } else { String::new() });
                out += "\n    ";
                out += &(if truthy(get(&l, "saveError")) { format!("<div class=\"mb-5 px-5 py-3 u-r-card u-bg-danger-soft u-danger text-sm font-semibold\"><i class=\"fas fa-circle-exclamation\"></i> {}</div>", eh(get(&l, "saveError"))) } else { String::new() });
                out += "\n\n    <!-- ==================== স্ট্যাটাস ==================== -->\n    <div class=\"grid grid-cols-1 sm:grid-cols-3 gap-4 mb-6\">\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">";
                out += &(t("ap5_bot_token"));
                out += "</p>\n            <p class=\"mt-2 text-base font-bold ";
                out += &(if truthy(get(st, "tokenSet")) { "u-text-1".to_string() } else { "u-danger".to_string() });
                out += " font-mono\">";
                out += &(if truthy(get(st, "tokenSet")) { eh(get(st, "tokenMasked")) } else { t("tg_not_set") });
                out += "</p>\n            <p class=\"mt-2\">";
                out += &(source_tag(get(st, "tokenSource")));
                out += "</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">";
                out += &(t("ap5_chat_id"));
                out += "</p>\n            <p class=\"mt-2 text-base font-bold ";
                out += &(if truthy(get(st, "chatId")) { "u-text-1".to_string() } else { "u-danger".to_string() });
                out += " font-mono\">";
                out += &(if truthy(get(st, "chatId")) { eh(get(st, "chatId")) } else { t("tg_not_set") });
                out += "</p>\n            <p class=\"mt-2\">";
                out += &(source_tag(get(st, "chatIdSource")));
                out += "</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">";
                out += &(t("tg_webhook_secret"));
                out += "</p>\n            <p class=\"mt-2 text-base font-bold ";
                out += &(if truthy(get(st, "webhookSecretSet")) { "u-success".to_string() } else { "u-warning".to_string() });
                out += "\">";
                out += &(if truthy(get(st, "webhookSecretSet")) { t("tg_is_set") } else { t("tg_is_not_set") });
                out += "</p>\n            <p class=\"text-xs u-text-2 mt-2\">";
                out += &(t("tg_env_only"));
                out += "</p>\n        </div>\n    </div>\n\n    <!-- ==================== কানেকশন টেস্ট ==================== -->\n    <div class=\"ui-card p-6 mb-6\">\n        <h2 class=\"font-semibold u-text-1 mb-1\"><i class=\"fas fa-plug u-brand\"></i> ";
                out += &(t("tg_conn_test"));
                out += "</h2>\n        <p class=\"text-sm u-text-2 mb-4\">";
                out += &(t("tg_conn_desc"));
                out += "</p>\n        <div class=\"flex flex-wrap gap-3\">\n            <button type=\"button\" data-run-test=\"false\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-vial\"></i> ";
                out += &(t("tg_verify_token"));
                out += "</button>\n            <button type=\"button\" data-run-test=\"true\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-paper-plane\"></i> ";
                out += &(t("tg_send_test_msg"));
                out += "</button>\n        </div>\n        <div id=\"testResult\" class=\"mt-4 text-sm\"></div>\n        ";
                out += &(last_test.clone());
                out += "\n    </div>\n\n    <p class=\"mb-6\"><a class=\"ui-btn ui-btn--secondary\" href=\"/admin/telegram/my-link\"><i class=\"fab fa-telegram\"></i> ";
                out += &(t("tg_link_title"));
                out += "</a></p>\n\n    <!-- ==================== সেটিংস ==================== -->\n    <form method=\"POST\" action=\"/admin/telegram/settings\" class=\"ui-card p-6 mb-6\">\n        <h2 class=\"font-semibold u-text-1 mb-4\"><i class=\"fas fa-sliders u-brand\"></i> ";
                out += &(t("tg_notif_settings"));
                out += "</h2>\n\n        <label class=\"flex items-center gap-3 py-2 mb-4\">\n            <input type=\"hidden\" name=\"enabled\" value=\"false\">\n            <input type=\"checkbox\" name=\"enabled\" value=\"true\" ";
                out += &(if truthy(get(st, "enabled")) { "checked".into() } else { String::new() });
                out += " class=\"w-5 h-5\">\n            <span class=\"text-sm font-medium u-text-1\">";
                out += &(t("tg_enable"));
                out += "\n                <span class=\"block text-xs u-text-2 font-normal\">";
                out += &(t("tg_enable_hint"));
                out += "</span>\n            </span>\n        </label>\n\n        <div class=\"mb-5\">\n            <label class=\"block text-sm font-medium mb-1.5 u-text-1\">";
                out += &(t("ap5_admin_chat_id"));
                out += "</label>\n            <input type=\"text\" name=\"chat_id\" value=\"";
                out += &(if get(st, "chatIdSource").as_str() == Some("database") { eh(&json!(or(get(st, "chatId"), ""))) } else { String::new() });
                out += "\"\n                placeholder=\"";
                out += &(if get(st, "chatIdSource").as_str() == Some("env") { format!("{}{}", eh(&json!(or(get(st, "chatId"), ""))), t("tg_from_env")) } else { t("tg_chatid_placeholder") });
                out += "\"\n                class=\"ui-input w-full font-mono\">\n            <p class=\"text-xs u-text-2 mt-1.5\">";
                out += &(t("tg_chatid_hint"));
                out += "</p>\n        </div>\n\n        <p class=\"text-sm font-medium u-text-1 mb-1\">";
                out += &(t("tg_which_events"));
                out += "</p>\n        <div class=\"mb-5\">";
                out += &(category_rows.clone());
                out += "</div>\n\n        <div class=\"flex flex-wrap items-center gap-3\">\n        <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 ";
                out += &(t("admin_2fa_stepup_placeholder"));
                out += "\" aria-label=\"2FA\" class=\"ui-input w-40 font-mono\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-floppy-disk\"></i> ";
                out += &(t("tg_save_settings"));
                out += "</button>\n        </div>\n    </form>\n\n    <!-- ==================== Bot Token ==================== -->\n    <form method=\"POST\" action=\"/admin/telegram/token\" class=\"ui-card p-6 mb-6\" data-confirm=\"";
                out += &(t("tg_token_confirm"));
                out += "\">\n        <h2 class=\"font-semibold u-text-1 mb-1\"><i class=\"fas fa-key u-warning\"></i> ";
                out += &(t("ap5_bot_token"));
                out += "</h2>\n        <p class=\"text-sm u-text-2 mb-4\">";
                out += &(t("tg_token_desc"));
                out += "</p>\n\n        ";
                out += &(if !truthy(get(st, "encryptionAvailable")) { format!("<div class=\"mb-4 px-4 py-3 u-r-card u-bg-danger-soft u-danger text-sm\"><i class=\"fas fa-lock\"></i> {}</div>", t("tg_no_enc_key")) } else { String::new() });
                out += "\n\n        <input type=\"hidden\" name=\"action\" value=\"set\">\n        <input type=\"password\" name=\"bot_token\" autocomplete=\"new-password\" placeholder=\"123456789:AAExxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"\n            class=\"ui-input w-full font-mono mb-4\">\n\n        <div class=\"flex flex-wrap gap-3\">\n            <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" placeholder=\"🔐 ";
                out += &(t("admin_2fa_stepup_placeholder"));
                out += "\" aria-label=\"2FA\" class=\"ui-input w-40 font-mono\">\n            <button type=\"submit\" ";
                out += &(if truthy(get(st, "encryptionAvailable")) { String::new() } else { "disabled".into() });
                out += " class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-rotate\"></i> ";
                out += &(t("tg_save_rotate"));
                out += "</button>\n            ";
                out += &(if get(st, "tokenSource").as_str() == Some("database") { format!("<button type=\"submit\" name=\"action\" value=\"clear\" formnovalidate class=\"ui-btn ui-btn--soft-danger\"><i class=\"fas fa-trash\"></i> {}</button>", t("tg_clear_db")) } else { String::new() });
                out += "\n        </div>\n    </form>\n\n    <div class=\"u-bg-subtle border u-border u-r-card p-5 text-sm u-text-2\">\n        <p class=\"font-semibold u-text-1 mb-2\">";
                out += &(t("tg_note"));
                out += "</p>\n        <ul class=\"list-disc pl-5 space-y-1\">\n            <li>";
                out += &(t("tg_note_1"));
                out += "</li>\n            <li>";
                out += &(t("tg_note_2"));
                out += "</li>\n            <li>";
                out += &(t("tg_note_3"));
                out += "</li>\n        </ul>\n    </div>\n</div>\n\n<script src=\"/js/views/admin-telegram.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "telegram", "title": t("ap5_telegram_integration"), "active": "telegram", "body": body}));
            format!("\n{out}\n")
        }
        "admin-withdrawals" => {

            let eh = |v: &Value| esc_html_q(v);
            let fmt_date = |v: &Value| -> String { match date_ms(Some(v)) {
                Some(ms) => { let (y, _, _, h, min, _) = ymd_hms(ms);
                    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
                    format!("{}, {y} {h12}:{min:02} {}", month_day(Some(v)), if h < 12 { "AM" } else { "PM" }) }
                None => "Invalid Date Invalid Date".into() } };
            let w_row = |w: &Value, is_pending: bool| -> String {
                let (color, label) = match get(w, "status").as_str() {
                    Some("approved") => ("u-bg-success-soft u-success", "Paid"),
                    Some("rejected") => ("u-bg-danger-soft u-danger", "Rejected"),
                    _ => ("u-bg-warning-soft u-warning", "Pending") };
                let actions = if is_pending {
                    format!("<div class=\"flex justify-center gap-2\"><button data-withdrawal-approve=\"{0}\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">{1}</button><button data-withdrawal-reject=\"{0}\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{2}</button></div>",
                        num_str(js_num(w.get("id"))), t("ap5_approve_txn"), t("ap5_reject"))
                } else { format!("<span class=\"text-xs u-text-2 font-medium\">{label}</span>") };
                format!("<tr id=\"wd-row-{}\"><td class=\"\"><div class=\"font-semibold\">{}</div><div class=\"text-xs u-text-2\">#{}</div></td><td class=\"font-mono u-danger u-mono u-strong\">৳ {}</td><td class=\"\"><div>{}</div><div class=\"text-xs u-text-2\">{}</div></td><td class=\"\">{}</td><td class=\"text-center is-center\"><span class=\"px-3 py-1 text-xs font-bold rounded-full {color}\">{label}</span></td><td class=\"text-center is-center\">{actions}</td></tr>",
                    string_of(w.get("id")), eh(get(w, "username")), string_of(w.get("user_id")),
                    locale_num(Some(&json!(js_num(w.get("amount")))), true),
                    eh(&json!(or(get(w, "method"), "-"))), eh(&json!(or(get(w, "account_number"), "-"))),
                    fmt_date(get(w, "created_at"))) };
            let pending_rows = {
                let s: String = get(&l, "pendingWithdrawals").as_array().cloned().unwrap_or_default()
                    .iter().map(|w| w_row(w, true)).collect();
                if s.is_empty() { format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("awd_no_pending")) } else { s } };
            let recent_rows: String = get(&l, "recentWithdrawals").as_array().cloned().unwrap_or_default()
                .iter().map(|w| w_row(w, false)).collect();
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex justify-between mb-6\">\n        <div>\n            <h2 class=\"text-2xl font-semibold\">";
                out += &(t("ap5_withdrawals_management"));
                out += "</h2>\n            <p class=\"text-sm u-text-2\">";
                out += &(or(get(&l, "pendingCount"), "0"));
                out += " pending withdrawals • Total: ৳ ";
                out += &(locale_num(Some(&json!(if truthy(get(&l, "pendingTotal")) { js_num(l.get("pendingTotal")) } else { 0.0 })), true));
                out += "</p>\n        </div>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto mb-8\">\n        <div class=\"px-6 py-4 border-b u-border font-semibold u-text-1\">";
                out += &(t("awd_pending"));
                out += " (";
                out += &(or(get(&l, "pendingCount"), "0"));
                out += ")</div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left\">";
                out += &(t("ap5_user"));
                out += "</th>\n                    <th class=\"text-left\">";
                out += &(t("ap5_amount"));
                out += "</th>\n                    <th class=\"text-left\">";
                out += &(t("ap5_method_details"));
                out += "</th>\n                    <th class=\"text-left\">";
                out += &(t("ap5_date"));
                out += "</th>\n                    <th class=\"text-center is-center\">";
                out += &(t("ap5_status"));
                out += "</th>\n                    <th class=\"text-center is-center\">";
                out += &(t("ap5_actions"));
                out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y\">";
                out += &(pending_rows.clone());
                out += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"ui-card p-5 mb-6\">\n        <form method=\"GET\" action=\"/admin/withdrawals\" class=\"flex flex-wrap items-end gap-3\">\n            <div>\n                <label class=\"block text-xs font-medium u-text-2 mb-1\">";
                out += &(t("ash_start_date"));
                out += "</label>\n                <input type=\"date\" name=\"from\" value=\"";
                out += &(eh(&json!(or(get(&l, "filterFrom"), ""))));
                out += "\" class=\"ui-input\">\n            </div>\n            <div>\n                <label class=\"block text-xs font-medium u-text-2 mb-1\">";
                out += &(t("ash_end_date"));
                out += "</label>\n                <input type=\"date\" name=\"to\" value=\"";
                out += &(eh(&json!(or(get(&l, "filterTo"), ""))));
                out += "\" class=\"ui-input\">\n            </div>\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-success\">🔍 ";
                out += &(t("ash_filter_btn"));
                out += "</button>\n            ";
                out += &(if truthy(get(&l, "filterFrom")) || truthy(get(&l, "filterTo")) { format!("<a href=\"/admin/withdrawals\" class=\"ui-btn ui-btn--secondary\">✕ {}</a>", t("ash_clear")) } else { String::new() });
                out += "\n        </form>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <div class=\"px-6 py-4 border-b u-border font-semibold u-text-1\">";
                out += &(if truthy(get(&l, "filterFrom")) || truthy(get(&l, "filterTo")) { t("ash_filtered_results") } else { t("ash_recent_30") });
                out += "</div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left\">";
                out += &(t("ap5_user"));
                out += "</th>\n                    <th class=\"text-left\">";
                out += &(t("ap5_amount"));
                out += "</th>\n                    <th class=\"text-left\">";
                out += &(t("ap5_method_details"));
                out += "</th>\n                    <th class=\"text-left\">";
                out += &(t("ap5_date"));
                out += "</th>\n                    <th class=\"text-center is-center\">";
                out += &(t("ap5_status"));
                out += "</th>\n                    <th class=\"text-center is-center\">";
                out += &(t("ap5_actions"));
                out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y\">";
                out += &(recent_rows.clone());
                out += "</tbody>\n        </table>\n    </div>\n</div>\n\n<script src=\"/js/views/admin-withdrawals.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "withdrawals", "title": t("ap5_withdrawals_management"), "active": "withdrawals", "body": body}));
            format!("\n{out}\n")
        }
        "admin-sms-deposit" => {

            let d = get(&l, "data");
            let when = |v: &Value| -> String {
                if !truthy(v) { return "—".into(); }
                match date_ms(Some(v)) { Some(ms) => { let (_, m, day, h, min, sec) = ymd_hms(ms + 6 * 3_600_000);
                    const MON: [&str; 12] = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
                    format!("{day:02} {}, {h:02}:{min:02}:{sec:02}", MON[(m - 1) as usize]) }
                    None => "Invalid Date".into() } };
            let money = |v: Option<&Value>| -> String {
                match v { None | Some(Value::Null) => "—".into(), Some(x) => {
                    let s = locale_num(Some(&json!(js_num(Some(x)))), true);
                    let s = match s.split_once('.') { None => format!("{s}.00"),
                        Some((_, frac)) if frac.len() == 1 => format!("{s}0"), _ => s };
                    format!("৳{s}") } } };
            let names = |v: &Value| -> String { provider_name(v).unwrap_or("").to_string() };
            let sims: Vec<Value> = get(d, "devices").as_array().cloned().unwrap_or_default().iter()
                .filter(|x| get(x, "status").as_str() == Some("active"))
                .flat_map(|x| get(x, "sims").as_array().cloned().unwrap_or_default().into_iter().map(move |s| {
                    let slot = if matches!(s.get("slot"), Some(Value::Null)) { "?".to_string() }
                        else { num_str(js_num(s.get("slot")) + 1.0) };
                    json!({"value": format!("{}|{}", string_of(x.get("id")), string_of(s.get("id"))),
                           "text": format!("{} · SIM {}{}", string_of(x.get("name")), slot,
                               if truthy(get(&s, "label")) { format!(" · {}", text(get(&s, "label"))) } else { String::new() })})
                })).collect();
            let sim_text = |a: &Value| -> String {
                let found = get(a, "sims").as_array().cloned().unwrap_or_default().into_iter()
                    .find(|x| strict_eq(x.get("id"), a.get("sim_id")));
                let slot = if matches!(a.get("sim_slot"), Some(Value::Null)) { "?".to_string() }
                    else { num_str(js_num(a.get("sim_slot")) + 1.0) };
                format!("SIM {slot}{}", match &found {
                    Some(s) if truthy(get(s, "label")) => format!(" · {}", text(get(s, "label"))),
                    _ => String::new() }) };
            let csrf = or(get(&l, "csrfToken"), "");
            let base = "/payment/admin/sms-deposit";
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "sms-deposit", "part": "open", "title": t("smsd_title"), "active": "sms-deposit", "pageHeader": {"phTitle": t("smsd_title"), "phSubtitle": t("smsd_subtitle")}})));
            out += "\n";
            out += "<div class=\"u-stack smsd\">\n  <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/stop-all\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n    <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--lg ui-btn--block smsd-stop\"><i class=\"fas fa-hand\" aria-hidden=\"true\"></i><span>";
            out += &(te("smsd_stop_all"));
            out += "</span></button>\n  </form>\n  <p class=\"u-small u-text-2\">";
            out += &(te("smsd_2fa_note"));
            out += "</p>\n  <p class=\"pm-2fa-missing u-danger\" id=\"pm-2fa-missing\" role=\"alert\" hidden>";
            out += &(te("admin_2fa_stepup_required"));
            out += "</p>\n  <nav class=\"smsd-tabs\" role=\"tablist\">\n    <button type=\"button\" class=\"smsd-tab is-on\" data-tab-btn=\"phones\" role=\"tab\" aria-selected=\"true\">";
            out += &(te("smsd_tab_phones"));
            out += "</button>\n    <button type=\"button\" class=\"smsd-tab\" data-tab-btn=\"numbers\" role=\"tab\" aria-selected=\"false\">";
            out += &(te("smsd_tab_numbers"));
            out += "</button>\n    <button type=\"button\" class=\"smsd-tab\" data-tab-btn=\"problems\" role=\"tab\" aria-selected=\"false\">";
            out += &(te("smsd_tab_problems"));
            out += "</button>\n    <button type=\"button\" class=\"smsd-tab\" data-tab-btn=\"settings\" role=\"tab\" aria-selected=\"false\">";
            out += &(te("smsd_tab_settings"));
            out += "</button>\n  </nav>\n\n  <div class=\"smsd-panel\" data-tab-panel=\"phones\">\n  ";
            if truthy(get(&l, "pairCode")) {
            out += "\n  <section class=\"ui-card smsd-card smsd-code\" role=\"status\">\n    <h2>";
            out += &(esc(&json!(js_replace(&t("smsd_code_title"), "{name}", &string_of(get(&l, "pairCode").get("name"))))));
            out += "</h2>\n    <strong class=\"u-mono\">";
            out += &(esc(get(get(&l, "pairCode"), "code")));
            out += "</strong>\n    <p class=\"u-small u-text-2\">";
            out += &(esc(&json!(js_replace(&t("smsd_code_note"), "{time}", &when(get(get(&l, "pairCode"), "expiresAt"))))));
            out += "</p>\n  </section>\n  ";
            }
            out += "\n\n<section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_phones"));
            out += "</h2>\n    ";
            if get(d, "devices").as_array().map_or(0, |a| a.len()) == 0 {
            out += "<p class=\"u-text-2\">";
            out += &(te("smsd_phones_empty"));
            out += "</p>";
            }
            out += "\n    <div class=\"smsd-list\">\n    ";
            for x in get(d, "devices").as_array().cloned().unwrap_or_default() { let x = &x;
            out += "\n      <article class=\"smsd-item\">\n        <header class=\"u-row smsd-head\"><strong>";
            out += &(esc(get(x, "name")));
            out += "</strong>\n          <span class=\"ui-badge ui-badge--sm ui-badge--";
            out += &(esc(&json!(if get(x, "status").as_str() != Some("active") { "neutral" } else if truthy(get(x, "silent")) { "danger" } else { "success" })));
            out += "\">";
            out += &(esc(&json!(t(if get(x, "status").as_str() != Some("active") { "smsd_revoked" } else if truthy(get(x, "silent")) { "smsd_silent" } else { "smsd_connected" }))));
            out += "</span></header>\n        ";
            if get(x, "status").as_str() == Some("active") {
            out += "\n        <dl class=\"apay-card__meta\">\n          <div><dt>";
            out += &(te("smsd_last_seen"));
            out += "</dt><dd>";
            out += &(esc(&json!(when(get(x, "last_seen_at")))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_battery"));
            out += "</dt><dd>";
            out += &(esc(&json!(if matches!(x.get("battery"), Some(Value::Null)) { "—".into() } else { format!("{}%", string_of(x.get("battery"))) })));
            out += &(esc(&json!(if truthy(get(x, "charging")) { " ⚡" } else { "" })));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_sim"));
            out += "</dt><dd>";
            out += &(esc(&json!(or(&json!(get(x, "sims").as_array().cloned().unwrap_or_default().iter().map(|s| format!("{}{}", if matches!(s.get("slot"), Some(Value::Null)) { "?".to_string() } else { num_str(js_num(s.get("slot")) + 1.0) }, if truthy(get(s, "label")) { format!(" · {}", text(get(s, "label"))) } else { String::new() })).collect::<Vec<_>>().join(", ")), "—"))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_queue"));
            out += "</dt><dd>";
            out += &(esc(&json!(if matches!(x.get("queue_count"), Some(Value::Null)) { "—".into() } else { string_of(x.get("queue_count")) })));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_version"));
            out += "</dt><dd>";
            out += &(esc(&json!(or(get(x, "app_version"), "—"))));
            out += "</dd></div>\n        </dl>\n        ";
            if get(x, "permissions_ok") == &json!(false) {
            out += "<p class=\"u-danger\">";
            out += &(te("smsd_perm_missing"));
            out += "</p>";
            }
            out += "\n        <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/devices/";
            out += &(esc(get(x, "id")));
            out += "/revoke\" data-confirm=\"";
            out += &(te("smsd_revoke_confirm"));
            out += "\"><input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger\">";
            out += &(te("smsd_revoke"));
            out += "</button></form>\n        ";
            }
            out += "\n      </article>\n    ";
            }
            out += "\n    </div>\n    <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/pair-code\" class=\"smsd-form\" data-pm-2fa-form>\n      <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n      <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(te("smsd_phone_name"));
            out += "</span><input class=\"ui-input\" type=\"text\" name=\"device_name\" maxlength=\"60\" autocomplete=\"off\" required></label>\n      ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("smsd_pair_btn"));
            out += "</button>\n    </form>\n  </section>\n  </div>\n  <div class=\"smsd-panel\" data-tab-panel=\"numbers\" hidden>\n  <section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_accounts"));
            out += "</h2>\n    ";
            if get(d, "accounts").as_array().map_or(0, |a| a.len()) == 0 {
            out += "<p class=\"u-text-2\">";
            out += &(te("smsd_accounts_empty"));
            out += "</p>";
            }
            out += "\n    <div class=\"smsd-list\">\n    ";
            for a in get(d, "accounts").as_array().cloned().unwrap_or_default() { let a = &a;
            out += "\n      <article class=\"smsd-item\">\n        <header class=\"u-row smsd-head\">\n          <strong>";
            out += &(esc(&json!(names(get(a, "provider")))));
            out += " · <span class=\"u-mono\">";
            out += &(esc(get(a, "account_number")));
            out += "</span></strong>\n          <span class=\"ui-badge ui-badge--sm ui-badge--";
            out += &(esc(&json!(match get(a, "mode").as_str() { Some("off") => "neutral", Some("watch") => "info", Some("on") => "success", _ => "" })));
            out += "\">";
            out += &(esc(&json!(t(&format!("smsd_mode_{}", string_of(a.get("mode")))))));
            out += "</span>\n          ";
            if truthy(get(a, "hold")) {
            out += "<span class=\"ui-badge ui-badge--sm ui-badge--danger\">";
            out += &(te("smsd_hold"));
            out += "</span>";
            }
            out += "\n        </header>\n        ";
            if truthy(get(a, "hold")) {
            out += "<p class=\"u-danger\">";
            out += &(esc(&json!(t(if get(a, "hold_reason").as_str() == Some("conflict") { "smsd_hold_conflict" } else { "smsd_hold_gap" }))));
            out += "</p>";
            }
            out += "\n        ";
            if !truthy(get(a, "sim_ok")) {
            out += "<p class=\"u-danger\">";
            out += &(te("smsd_sim_missing"));
            out += "</p>";
            }
            out += "\n        ";
            if !truthy(get(a, "method_ok")) {
            out += "<p class=\"u-danger\">";
            out += &(te("smsd_method_changed"));
            out += "</p>";
            }
            out += "\n        ";
            if matches!(a.get("balance"), Some(Value::Null)) {
            out += "<p class=\"u-warning\">";
            out += &(te("smsd_balance_needed"));
            out += "</p>";
            }
            out += "\n        <dl class=\"apay-card__meta\">\n          <div><dt>";
            out += &(te("smsd_type"));
            out += "</dt><dd>";
            out += &(esc(&json!(t(&format!("account_type_{}", string_of(a.get("account_type")))))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_phone_sim"));
            out += "</dt><dd>";
            out += &(esc(get(a, "device_name")));
            out += " · ";
            out += &(esc(&json!(sim_text(a))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_balance"));
            out += "</dt><dd class=\"u-num\">";
            out += &(esc(&json!(money(a.get("balance")))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_last_sms"));
            out += "</dt><dd>";
            out += &(esc(&json!(when(get(a, "last_sms_at")))));
            out += "</dd></div>\n          ";
            if truthy(get(a, "waiting")) {
            out += "<div><dt>";
            out += &(te("smsd_waiting"));
            out += "</dt><dd>";
            out += &(esc(get(a, "waiting")));
            out += "</dd></div>";
            }
            out += "\n          ";
            if truthy(get(a, "gap")) {
            out += "\n          <div><dt>";
            out += &(te("smsd_gap_expected"));
            out += "</dt><dd class=\"u-num\">";
            out += &(esc(&json!(money(get(a, "gap").get("expected")))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_gap_actual"));
            out += "</dt><dd class=\"u-num\">";
            out += &(esc(&json!(money(get(a, "gap").get("actual")))));
            out += "</dd></div>\n          <div><dt>";
            out += &(te("smsd_gap_diff"));
            out += "</dt><dd class=\"u-num\">";
            out += &(esc(&json!(money(get(a, "gap").get("diff")))));
            out += "</dd></div>\n          ";
            }
            out += "\n        </dl>\n        <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/accounts/";
            out += &(esc(get(a, "id")));
            out += "/mode\" class=\"smsd-form\" data-pm-2fa-form>\n          <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n          <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(te("smsd_mode"));
            out += "</span>\n            <select class=\"ui-select\" name=\"mode\">\n              <option value=\"watch\"";
            out += &(esc(&json!(if get(a, "mode").as_str() != Some("on") { " selected" } else { "" })));
            out += ">";
            out += &(te("smsd_mode_watch"));
            out += "</option>\n              <option value=\"on\"";
            out += &(esc(&json!(if get(a, "mode").as_str() == Some("on") { " selected" } else { "" })));
            out += ">";
            out += &(te("smsd_mode_on"));
            out += "</option>\n            </select></label>\n          ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("smsd_save"));
            out += "</button>\n        </form>\n        <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/accounts/";
            out += &(esc(get(a, "id")));
            out += "/balance\" class=\"smsd-form\" data-pm-2fa-form>\n          <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n          <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(te("smsd_balance_real"));
            out += "</span>\n            <input class=\"ui-input\" type=\"text\" name=\"balance\" inputmode=\"decimal\" autocomplete=\"off\" placeholder=\"1234.50\" required></label>\n          ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n          <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">";
            out += &(te("smsd_balance_set"));
            out += "</button>\n        </form>\n        <div class=\"u-row smsd-acts\">\n          ";
            if get(a, "mode").as_str() != Some("off") {
            out += "\n          <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/accounts/";
            out += &(esc(get(a, "id")));
            out += "/off\"><input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger\">";
            out += &(te("smsd_turn_off"));
            out += "</button></form>\n          ";
            }
            out += "\n          <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/accounts/";
            out += &(esc(get(a, "id")));
            out += "/remove\" data-confirm=\"";
            out += &(te("smsd_remove_confirm"));
            out += "\"><input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--ghost\">";
            out += &(te("smsd_remove"));
            out += "</button></form>\n        </div>\n      </article>\n    ";
            }
            out += "\n    </div>\n    <details class=\"smsd-more\"";
            out += &(esc(&json!(if get(d, "accounts").as_array().is_some_and(|a| !a.is_empty()) { "" } else { " open" })));
            out += ">\n      <summary>";
            out += &(te("smsd_link"));
            out += "</summary>\n      ";
            if sims.is_empty() || get(d, "methods").as_array().map_or(0, |a| a.len()) == 0 {
            out += "<p class=\"u-text-2\">";
            out += &(te("smsd_link_need"));
            out += "</p>";
            } else {
            out += "\n      <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/accounts\" class=\"smsd-form\" data-pm-2fa-form>\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n        <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(te("smsd_phone_sim"));
            out += "</span>\n          <select class=\"ui-select\" name=\"sim\" required>";
            for s in &sims { let s = s;
            out += "<option value=\"";
            out += &(esc(get(s, "value")));
            out += "\">";
            out += &(esc(get(s, "text")));
            out += "</option>";
            }
            out += "</select></label>\n        <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(te("smsd_number"));
            out += "</span>\n          <select class=\"ui-select\" name=\"payment_method_id\" required>";
            for m in get(d, "methods").as_array().cloned().unwrap_or_default() { let m = &m;
            out += "<option value=\"";
            out += &(esc(get(m, "id")));
            out += "\">";
            out += &(esc(&json!(names(get(m, "method")))));
            out += " · ";
            out += &(esc(get(m, "account_number")));
            out += " · ";
            out += &(esc(&json!(t(&format!("account_type_{}", string_of(m.get("account_type")))))));
            out += "</option>";
            }
            out += "</select></label>\n        ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("smsd_link_btn"));
            out += "</button>\n      </form>\n      <p class=\"u-small u-text-2\">";
            out += &(te("smsd_link_note"));
            out += "</p>\n      ";
            }
            out += "\n    </details>\n  </section>\n  </div>\n  <div class=\"smsd-panel\" data-tab-panel=\"problems\" hidden>\n  <div id=\"sms-health\" data-url=\"";
            out += &(esc(&json!(base)));
            out += "/status\">";
            out += &(render(root, "sms-health", locals_json, lang, stamp));
            out += "</div>\n  </div>\n  <div class=\"smsd-panel\" data-tab-panel=\"settings\" hidden>\n  <section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_gate_title"));
            out += "</h2>\n    <p class=\"u-small u-text-2\">";
            out += &(te("smsd_gate_note"));
            out += "</p>\n    <p class=\"u-small\"><span class=\"ui-badge ui-badge--sm ui-badge--";
            out += &(esc(&json!(if truthy(get(d, "gatePinSet")) { "success" } else { "neutral" })));
            out += "\">";
            out += &(esc(&json!(t(if truthy(get(d, "gatePinSet")) { "smsd_gate_custom" } else { "smsd_gate_default" }))));
            out += "</span></p>\n    <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/gate-pin\" class=\"smsd-form\" data-pm-2fa-form>\n      <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n      <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(te("smsd_gate_new"));
            out += "</span><input class=\"ui-input\" type=\"password\" name=\"pin\" inputmode=\"numeric\" autocomplete=\"off\" minlength=\"4\" maxlength=\"8\" pattern=\"[0-9]*\" placeholder=\"● ● ● ● ● ●\" required></label>\n      ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("smsd_gate_save"));
            out += "</button>\n    </form>\n  </section>\n  \n  <section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_formats"));
            out += "</h2>\n    <p class=\"u-small u-text-2\">";
            out += &(te("smsd_formats_note"));
            out += "</p>\n    ";
            if get(d, "formats").as_array().map_or(0, |a| a.len()) == 0 {
            out += "<p class=\"u-text-2\">";
            out += &(te("smsd_formats_empty"));
            out += "</p>";
            }
            out += "\n    <div class=\"smsd-list\">\n    ";
            for f in get(d, "formats").as_array().cloned().unwrap_or_default() { let f = &f;
            out += "\n      <article class=\"smsd-item\">\n        <header class=\"u-row smsd-head\"><strong class=\"u-mono\">";
            out += &(esc(get(f, "format_key")));
            out += "</strong>\n          <span class=\"ui-badge ui-badge--sm ui-badge--";
            out += &(esc(&json!(if truthy(get(f, "confirmed")) { "success" } else { "warning" })));
            out += "\">";
            out += &(esc(&json!(t(if truthy(get(f, "confirmed")) { "smsd_fmt_ok" } else { "smsd_fmt_unsure" }))));
            out += "</span></header>\n        <div class=\"smsd-pair\">\n          <div><span class=\"ui-label\">";
            out += &(te("smsd_raw"));
            out += " (";
            out += &(esc(get(f, "sender")));
            out += ")</span><p class=\"smsd-raw\">";
            out += &(esc(&json!(or(get(f, "raw"), "—"))));
            out += "</p></div>\n          <dl class=\"apay-card__meta\">\n            <div><dt>";
            out += &(te("smsd_kind"));
            out += "</dt><dd>";
            out += &(esc(&json!(t(if get(f, "kind").as_str() == Some("in") { "smsd_kind_in" } else { "smsd_kind_out" }))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_amount"));
            out += "</dt><dd>";
            out += &(esc(&json!(money(f.get("amount")))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_customer"));
            out += "</dt><dd class=\"u-mono\">";
            out += &(esc(&json!(or(get(f, "customer_number"), &t("smsd_customer_none")))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_trx"));
            out += "</dt><dd class=\"u-mono\">";
            out += &(esc(&json!(or(get(f, "trx_key"), "—"))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_fee"));
            out += "</dt><dd>";
            out += &(esc(&json!(money(f.get("fee")))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_commission"));
            out += "</dt><dd>";
            out += &(esc(&json!(money(f.get("commission")))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_balance"));
            out += "</dt><dd>";
            out += &(esc(&json!(money(f.get("balance")))));
            out += "</dd></div>\n            <div><dt>";
            out += &(te("smsd_sms_time"));
            out += "</dt><dd>";
            out += &(esc(&json!(when(get(f, "sms_time")))));
            out += "</dd></div>\n          </dl>\n        </div>\n        ";
            if truthy(get(f, "confirmed")) {
            out += "\n        <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/formats/unconfirm\"><input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\"><input type=\"hidden\" name=\"format_key\" value=\"";
            out += &(esc(get(f, "format_key")));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--ghost\">";
            out += &(te("smsd_fmt_undo"));
            out += "</button></form>\n        ";
            } else {
            out += "\n        <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/formats/confirm\" class=\"smsd-form\" data-pm-2fa-form>\n          <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\"><input type=\"hidden\" name=\"format_key\" value=\"";
            out += &(esc(get(f, "format_key")));
            out += "\"><input type=\"hidden\" name=\"record_id\" value=\"";
            out += &(esc(get(f, "id")));
            out += "\">\n          ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n          <button type=\"submit\" class=\"ui-btn ui-btn--success\">";
            out += &(te("smsd_fmt_confirm"));
            out += "</button>\n        </form>\n        ";
            }
            out += "\n      </article>\n    ";
            }
            out += "\n    </div>\n  </section>\n\n<section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_unknown"));
            out += "</h2>\n    ";
            if get(d, "unknown").as_array().map_or(0, |a| a.len()) == 0 {
            out += "<p class=\"u-text-2\">";
            out += &(te("smsd_unknown_empty"));
            out += "</p>";
            }
            out += "\n    <div class=\"smsd-list\">\n    ";
            for r in get(d, "unknown").as_array().cloned().unwrap_or_default() { let r = &r;
            out += "\n      <article class=\"smsd-item\">\n        <header class=\"u-row smsd-head\"><strong>";
            out += &(esc(&json!(names(get(r, "provider")))));
            out += "</strong><span class=\"ui-badge ui-badge--sm ui-badge--";
            out += &(esc(&json!(match get(r, "status").as_str() { Some("unused") => "info", Some("used") => "success", Some("expired") => "neutral", Some("unknown") => "warning", Some("conflict") => "danger", _ => "" })));
            out += "\">";
            out += &(esc(&json!(t(&format!("smsd_st_{}", string_of(r.get("status")))))));
            out += "</span><span class=\"u-small u-text-2\">";
            out += &(esc(&json!(when(get(r, "phone_time")))));
            out += "</span></header>\n        <p class=\"smsd-raw\">";
            out += &(esc(&json!(or(get(r, "raw"), "—"))));
            out += "</p>\n      </article>\n    ";
            }
            out += "\n    </div>\n  </section>\n\n<section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_limits"));
            out += "</h2>\n    <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/limits\" class=\"smsd-form\" data-pm-2fa-form>\n      <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n      ";
            for k in ["max_per_deposit", "max_user_day", "max_total_day"] {
            out += "\n      <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(esc(&json!(t(&format!("smsd_{k}")))));
            out += "</span><input class=\"ui-input\" type=\"text\" inputmode=\"numeric\" name=\"";
            out += &(esc(&json!(k)));
            out += "\" value=\"";
            out += &(esc(get(get(d, "cfg"), k)));
            out += "\" required></label>\n      ";
            }
            out += "\n      ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("smsd_save"));
            out += "</button>\n    </form>\n  </section>\n\n<section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_senders"));
            out += "</h2>\n    <p class=\"u-small u-text-2\">";
            out += &(te("smsd_senders_note"));
            out += "</p>\n    <form method=\"POST\" action=\"";
            out += &(esc(&json!(base)));
            out += "/senders\" class=\"smsd-form\" data-pm-2fa-form>\n      <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(csrf.clone())));
            out += "\">\n      ";
            for p in get(d, "providers").as_array().cloned().unwrap_or_default() { let p = &p;
            out += "\n      <label class=\"ui-field\"><span class=\"ui-label\">";
            out += &(esc(&json!(names(p))));
            out += "</span><input class=\"ui-input\" type=\"text\" name=\"senders_";
            out += &(esc(p));
            out += "\" value=\"";
            out += &(esc(&json!(get(get(get(d, "cfg"), "senders"), &text(p)).as_array().cloned().unwrap_or_default().iter().map(|v| if v.is_null() { String::new() } else { text(v) }).collect::<Vec<_>>().join(", "))));
            out += "\" autocomplete=\"off\"></label>\n      ";
            }
            out += "\n      ";
            out += &(render(root, "sms-2fa", locals_json, lang, stamp));
            out += "\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("smsd_save"));
            out += "</button>\n    </form>\n  </section>\n\n<section class=\"ui-card smsd-card\">\n    <h2>";
            out += &(te("smsd_recent"));
            out += "</h2>\n    ";
            if get(d, "recent").as_array().map_or(0, |a| a.len()) == 0 {
            out += "<p class=\"u-text-2\">";
            out += &(te("smsd_recent_empty"));
            out += "</p>";
            }
            out += "\n    <div class=\"smsd-list\">\n    ";
            for r in get(d, "recent").as_array().cloned().unwrap_or_default() { let r = &r;
            out += "\n      <article class=\"smsd-item\">\n        <header class=\"u-row smsd-head\"><strong>";
            out += &(esc(&json!(names(get(r, "provider")))));
            if truthy(get(r, "kind")) {
            out += " · ";
            out += &(esc(&json!(if get(r, "kind").as_str() == Some("in") { "+" } else { "−" })));
            out += &(esc(&json!(money(r.get("amount")))));
            }
            out += "</strong>\n          <span class=\"ui-badge ui-badge--sm ui-badge--";
            out += &(esc(&json!(match get(r, "status").as_str() { Some("unused") => "info", Some("used") => "success", Some("expired") => "neutral", Some("unknown") => "warning", Some("conflict") => "danger", _ => "" })));
            out += "\">";
            out += &(esc(&json!(t(&format!("smsd_st_{}", string_of(r.get("status")))))));
            out += "</span></header>\n        <p class=\"u-small u-text-2\">";
            out += &(esc(&json!(when(get(r, "phone_time")))));
            if truthy(get(r, "trx_key")) {
            out += " · <span class=\"u-mono\">";
            out += &(esc(get(r, "trx_key")));
            out += "</span>";
            }
            if truthy(get(r, "customer_number")) {
            out += " · <span class=\"u-mono\">";
            out += &(esc(get(r, "customer_number")));
            out += "</span>";
            }
            out += "</p>\n        <p class=\"u-small\">";
            if get(r, "status").as_str() != Some("unknown") {
            out += &(esc(&json!(t(if truthy(get(r, "balance_ok")) { "smsd_bal_ok" } else { "smsd_bal_no" }))));
            }
            if !matches!(r.get("prev_balance"), Some(Value::Null)) {
            out += " · ";
            out += &(esc(&json!(money(r.get("prev_balance")))));
            out += " → ";
            out += &(esc(&json!(money(r.get("balance")))));
            }
            if get(r, "source").as_str() == Some("catchup") {
            out += " · ";
            out += &(te("smsd_catchup"));
            }
            if truthy(get(r, "auto_approved_at")) {
            out += " · <b class=\"u-success\">";
            out += &(esc(&json!(js_replace(&t("smsd_auto_done"), "{id}", &string_of(r.get("matched_request_id"))))));
            out += "</b>";
            } else if truthy(get(r, "matched_request_id")) {
            out += " · ";
            out += &(esc(&json!(js_replace(&t("smsd_hand_done"), "{id}", &string_of(r.get("matched_request_id"))))));
            } else if truthy(get(r, "would_request_id")) {
            out += " · <b class=\"u-info\">";
            out += &(esc(&json!(js_replace(&t("smsd_would_id"), "{id}", &string_of(r.get("would_request_id"))))));
            out += "</b>";
            }
            out += "</p>\n      </article>\n    ";
            }
            out += "\n    </div>\n  </section>\n  </div>\n</div>\n<script src=\"/js/views/payment-admin-2fa.js\"></script>\n<script src=\"/js/views/sms-health.js\"></script>\n<script src=\"/js/views/sms-deposit-tabs.js\"></script>\n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")})));
            out += "\n";
            out
        }
        _ => return None,
    })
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
        "admin-contest-payouts" => {
            out += &admin_layout(root, l, lang, stamp, json!({"pageId":"contest-payouts","part":"open","title":t("admin_title_contest_payouts"),"active":"leaderboard","pageHeader":{"phTitle":t("acp_title"),"phSubtitle":t("acp_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if truthy(get(l,"saved")) {
            out += "\n        <div class=\"ui-card dz36-1\">\n          <i class=\"fas fa-check-circle\"></i> ";
            out += &(te("admin_msg_updated_successfully"));
            out += "\n        </div>\n      ";
            }
            out += "\n      ";
            if truthy(get(l,"saveError")) {
            out += "\n        <div class=\"ui-card dz36-2\">\n          <i class=\"fas fa-circle-exclamation\"></i> ";
            out += &(esc(get(l,"saveError")));
            out += "\n        </div>\n      ";
            }
            out += "\n\n      <div class=\"ui-card dz36-3\">\n        <form class=\"dz36-4\" method=\"GET\" action=\"/admin/leaderboard/contest/payouts\">\n          <label class=\"dz36-5\">";
            out += &(te("admin_label_months_ago"));
            out += "</label>\n          <select class=\"ui-select dz36-6\" name=\"months\" data-auto-submit>\n            ";
            for i in 1..=12i64 {
            out += "\n              <option value=\"";
            out += &(esc(&json!(i)));
            out += "\" ";
            out += &(esc(&json!(if strict_eq(l.get("monthsBack"), Some(&json!(i))) {"selected"} else {""})));
            out += ">";
            out += &(esc(&json!(js_replace(&t("acp_months_ago"),"{n}",&i.to_string()))));
            out += "</option>\n            ";
            }
            out += "\n          </select>\n          <span class=\"dz36-7\">";
            out += &(esc(&json!(or(get(l,"monthName"),"—"))));
            out += "</span>\n          <a class=\"ui-btn ui-btn--sm dz36-8\" href=\"/admin/leaderboard\"><i class=\"fas fa-arrow-left\"></i> ";
            out += &(te("admin_back_to_leaderboard"));
            out += "</a>\n        </form>\n      </div>\n\n      <div class=\"ui-card dz36-9\">\n        <div class=\"ui-card__head\">";
            out += &(esc(&json!(or(get(l,"monthName"),"—"))));
            out += " — ";
            out += &(te("acp_top5"));
            out += "</div>\n        <div class=\"dz36-10\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr>\n                <th>";
            out += &(te("admin_col_rank"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_user"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_referrals"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_prize"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_status"));
            out += "</th>\n                <th>";
            out += &(te("admin_payout_details"));
            out += "</th>\n                <th class=\"dz36-11\">";
            out += &(te("admin_col_action"));
            out += "</th>\n              </tr>\n            </thead>\n            <tbody>\n              ";
            let payouts = get(l,"payouts").as_array().cloned().unwrap_or_default(); if truthy(get(l,"payouts")) && !payouts.is_empty() {
            out += "\n                ";
            for p in &payouts {
            out += "\n                  <tr>\n                    <td class=\"lb-rank\">#";
            out += &(esc(get(p,"rank")));
            out += "</td>\n                    <td>@";
            out += &(esc(&json!(or(get(p,"username"),"—"))));
            out += "</td>\n                    <td>";
            out += &(esc(get(p,"referrals_count")));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(or(get(p,"prize_label"),"—"))));
            out += "</td>\n                    <td>\n                      ";
            if get(p,"status").as_str()==Some("paid") {
            out += "\n                        <span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_status_paid"));
            out += "</span>\n                      ";
            } else {
            out += "\n                        <span class=\"ui-badge ui-badge--warning\">";
            out += &(te("admin_status_unpaid"));
            out += "</span>\n                      ";
            }
            out += "\n                    </td>\n                    <td class=\"dz36-12\">\n                      ";
            if get(p,"status").as_str()==Some("paid") {
            out += "\n                        ";
            out += &(esc(&json!(if truthy(get(p,"paid_at")) { gb_bn(p.get("paid_at"), get(l,"lang").as_str()==Some("en")) } else { "—".into() })));
            out += "<br>\n                        by ";
            out += &(esc(&json!(or(get(p,"paid_by_username"),"—"))));
            out += "\n                        ";
            if truthy(get(p,"notes")) {
            out += "<br>";
            out += &(te("abk_note"));
            out += " ";
            out += &(esc(get(p,"notes")));
            }
            out += "\n                      ";
            } else {
            out += "—";
            }
            out += "\n                    </td>\n                    <td class=\"dz36-13\">\n                      ";
            if get(p,"status").as_str()==Some("pending") {
            out += "\n                        <button type=\"button\" class=\"ui-btn ui-btn--sm ui-btn--soft-success\" data-markpaid-id=\"";
            out += &(esc(get(p,"id")));
            out += "\" data-markpaid-name=\"";
            out += &(esc(&json!(or(get(p,"username"),""))));
            out += "\"><i class=\"fas fa-check\"></i> ";
            out += &(te("admin_btn_mark_paid"));
            out += "</button>\n                      ";
            } else {
            out += "\n                        <span class=\"dz36-14\">";
            out += &(te("admin_label_final"));
            out += "</span>\n                      ";
            }
            out += "\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"7\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_month_winners"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_payout_history_heading"));
            out += "</div>\n        <div class=\"dz36-10\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr><th>";
            out += &(te("admin_col_month"));
            out += "</th><th>";
            out += &(te("admin_col_rank"));
            out += "</th><th>";
            out += &(te("admin_col_user"));
            out += "</th><th>";
            out += &(te("admin_col_prize"));
            out += "</th><th>";
            out += &(te("admin_col_payout_date"));
            out += "</th><th>";
            out += &(te("admin_col_admin"));
            out += "</th></tr>\n            </thead>\n            <tbody>\n              ";
            let history = get(l,"history").as_array().cloned().unwrap_or_default(); if truthy(get(l,"history")) && !history.is_empty() {
            out += "\n                ";
            for h in &history {
            out += "\n                  <tr>\n                    <td>";
            out += &(esc(get(h,"contest_month")));
            out += "</td>\n                    <td>#";
            out += &(esc(get(h,"rank")));
            out += "</td>\n                    <td>@";
            out += &(esc(&json!(or(get(h,"username"),"—"))));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(or(get(h,"prize_label"),"—"))));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(if truthy(get(h,"paid_at")) { gb_bn(h.get("paid_at"), get(l,"lang").as_str()==Some("en")) } else { "—".into() })));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(or(get(h,"paid_by_username"),"—"))));
            out += "</td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"6\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_payouts"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n    \n  \n\n  <!-- Mark Paid Modal -->\n  <div class=\"ui-modal-overlay\" id=\"markPaidModal\" data-ui-modal hidden>\n    <div class=\"ui-modal\" role=\"dialog\" aria-modal=\"true\">\n      <div class=\"ui-modal__head\">\n        <h3>";
            out += &(te("admin_confirm_prize_heading"));
            out += "</h3>\n        <button class=\"ui-modal__close\" data-modal-close=\"markPaidModal\"><i class=\"fas fa-times\"></i></button>\n      </div>\n      <form method=\"POST\" id=\"markPaidForm\">\n        <div class=\"ui-modal__body\">\n          <p class=\"dz36-15\"><span id=\"markPaidUsername\"></span> ";
            out += &(te("admin_confirm_prize_note"));
            out += "</p>\n          <textarea class=\"ui-input\" name=\"notes\" rows=\"2\" placeholder=\"";
            out += &(te("admin_field_note_optional_trx"));
            out += "\"></textarea>\n          <input type=\"hidden\" name=\"months\" value=\"";
            out += &(esc(get(l,"monthsBack")));
            out += "\">\n        </div>\n        <div class=\"ui-modal__foot\">\n          <button type=\"button\" class=\"ui-btn\" data-modal-close=\"markPaidModal\">";
            out += &(te("admin_btn_cancel"));
            out += "</button>\n          <button type=\"submit\" class=\"ui-btn ui-btn--soft-success\"><i class=\"fas fa-check\"></i> ";
            out += &(te("admin_btn_confirm"));
            out += "</button>\n        </div>\n      </form>\n    </div>\n  </div>\n\n  <script src=\"/js/views/admin-contest-payouts.js\"></script>\n";
            out += &admin_layout(root, l, lang, stamp, json!({"part":"close","__resolved":get(l,"__resolvedClose")}));
            out += "\n";
        }
        "admin-localization" => {
            out += &admin_layout(root, l, lang, stamp, json!({"pageId":"localization","part":"open","title":t("admin_title_localization"),"active":"localization","pageHeader":{"phTitle":"Localization Management","phSubtitle":t("alo_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div class=\"loc-toolbar\">\n        <span class=\"stat-pill\"><i class=\"fas fa-database\"></i> ";
            out += &(te("alo_total_key"));
            out += " ";
            out += &(esc(get(l,"total")));
            out += "</span>\n        <span class=\"stat-pill";
            out += &(esc(&json!(if js_num(l.get("missingCount")) > 0.0 {" stat-pill--danger"} else {""})));
            out += "\">\n          <i class=\"fas fa-triangle-exclamation\"></i> Missing Translation: ";
            out += &(esc(get(l,"missingCount")));
            out += "\n        </span>\n        <form method=\"GET\" action=\"/admin/localization\" class=\"ui-filterbar__search dz46-1\">\n          <input class=\"ui-input cell-input dz46-2\" type=\"text\" name=\"q\" placeholder=\"";
            out += &(te("admin_ph_search_key_or_text"));
            out += "\" value=\"";
            out += &(esc(get(l,"q")));
            out += "\">\n          <button class=\"ui-btn--sm dz46-3\">";
            out += &(te("admin_btn_search"));
            out += "</button>\n        </form>\n        <a href=\"/admin/localization/export/bn\" class=\"ui-btn--sm dz46-4\"><i class=\"fas fa-download\"></i> ";
            out += &(te("admin_loc_export_bn"));
            out += "</a>\n        <a href=\"/admin/localization/export/en\" class=\"ui-btn--sm dz46-4\"><i class=\"fas fa-download\"></i> ";
            out += &(te("admin_loc_export_en"));
            out += "</a>\n        <form class=\"dz46-5\" method=\"POST\" action=\"/admin/localization/refresh-cache\">\n          <button class=\"ui-btn--sm dz46-6\" data-loading-label=\"Refreshing...\"><i class=\"fas fa-rotate\"></i> ";
            out += &(te("admin_btn_cache_refresh"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"import-box\">\n        <b class=\"dz46-7\">";
            out += &(te("admin_btn_import_json"));
            out += "</b>\n        <form method=\"POST\" action=\"/admin/localization/import/bn\" data-prep-import=\"bn\">\n          <input type=\"hidden\" name=\"json\" id=\"importJsonBn\">\n        </form>\n        <form method=\"POST\" action=\"/admin/localization/import/en\" data-prep-import=\"en\">\n          <input type=\"hidden\" name=\"json\" id=\"importJsonEn\">\n        </form>\n        <textarea class=\"ui-textarea\" id=\"importTextarea\" placeholder='{\"key_name\": \"' + t(\"alo_value\") + '\"}'></textarea>\n        <div class=\"dz46-8\">\n          <button type=\"button\" class=\"ui-btn--sm dz46-9\" data-submit-import=\"bn\">";
            out += &(te("admin_loc_import_bn"));
            out += "</button>\n          <button type=\"button\" class=\"ui-btn--sm dz46-10\" data-submit-import=\"en\">";
            out += &(te("admin_loc_import_en"));
            out += "</button>\n          <label class=\"ui-btn--sm dz46-11\">\n            ";
            out += &(te("admin_btn_load_from_file"));
            out += " <input class=\"dz46-12\" type=\"file\" accept=\".json\" data-load-file>\n          </label>\n        </div>\n      </div>\n\n      <div class=\"import-box\">\n        <b class=\"dz46-7\">";
            out += &(te("admin_loc_create_key"));
            out += "</b>\n        <form class=\"dz46-13\" method=\"POST\" action=\"/admin/localization/create\">\n          <input class=\"ui-input cell-input dz46-14\" type=\"text\" name=\"key\" placeholder=\"key_name (a-z, 0-9, _)\" required>\n          <input class=\"ui-input cell-input dz46-2\" type=\"text\" name=\"bn\" placeholder=\"";
            out += &(te("admin_ph_bangla_text"));
            out += "\">\n          <input class=\"ui-input cell-input dz46-2\" type=\"text\" name=\"en\" placeholder=\"";
            out += &(te("admin_ph_english_text"));
            out += "\">\n          <button class=\"ui-btn--sm dz46-9\">";
            out += &(te("admin_btn_create"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"loc-table-wrap\">\n        <table class=\"ui-table ui-table--cards loc-table\">\n          <thead>\n            <tr><th>";
            out += &(te("admin_col_key"));
            out += "</th><th>";
            out += &(te("ap5_bangla_bn"));
            out += "</th><th>";
            out += &(te("ap5_english_en"));
            out += "</th><th>";
            out += &(te("admin_col_status"));
            out += "</th><th>";
            out += &(te("admin_col_action"));
            out += "</th></tr>\n          </thead>\n          <tbody>\n            ";
            for r in &get(l,"rows").as_array().cloned().unwrap_or_default() {
            out += "\n            <tr>\n              <td><span class=\"key-code\">";
            out += &(esc(get(r,"key")));
            out += "</span></td>\n              <td>\n                <form method=\"POST\" action=\"/admin/localization/update\" class=\"row-form dz46-15\">\n                  <input type=\"hidden\" name=\"key\" value=\"";
            out += &(esc(get(r,"key")));
            out += "\">\n                  <input type=\"hidden\" name=\"en\" value=\"";
            out += &(esc(get(r,"en")));
            out += "\" class=\"en-mirror\">\n                  <input class=\"ui-input cell-input ";
            out += &(esc(&json!(if truthy(get(r,"missingBn")) {"missing"} else {""})));
            out += "\" type=\"text\" name=\"bn\" value=\"";
            out += &(esc(get(r,"bn")));
            out += "\">\n              </td>\n              <td>\n                  <input class=\"ui-input cell-input ";
            out += &(esc(&json!(if truthy(get(r,"missingEn")) {"missing"} else {""})));
            out += "\" type=\"text\" name=\"en_display\" data-en-mirror value=\"";
            out += &(esc(get(r,"en")));
            out += "\">\n              </td>\n              <td>\n                ";
            if truthy(get(r,"missingBn")) || truthy(get(r,"missingEn")) {
            out += "<span class=\"badge-missing\">";
            out += &(te("admin_label_missing"));
            out += "</span>";
            } else {
            out += "<span class=\"dz46-16\">";
            out += &(te("admin_status_ok"));
            out += "</span>";
            }
            out += "\n              </td>\n              <td>\n                  <button type=\"submit\" class=\"ui-btn--sm dz46-6\">";
            out += &(te("admin_btn_save"));
            out += "</button>\n                </form>\n                <form class=\"dz46-5\" method=\"POST\" action=\"/admin/localization/delete\" data-confirm=\"";
            out += &(te("alo_delete_confirm"));
            out += "\">\n                  <input type=\"hidden\" name=\"key\" value=\"";
            out += &(esc(get(r,"key")));
            out += "\">\n                  <button class=\"ui-btn--sm dz46-17\">";
            out += &(te("admin_btn_delete"));
            out += "</button>\n                </form>\n              </td>\n            </tr>\n            ";
            }
            out += "\n          </tbody>\n        </table>\n      </div>\n\n    \n  \n\n  <script src=\"/js/admin-localization.js\"></script>\n";
            out += &admin_layout(root, l, lang, stamp, json!({"part":"close","__resolved":get(l,"__resolvedClose")}));
            out += "\n";
        }
        "admin-security-status" => {
            out += &admin_layout(root, l, lang, stamp, json!({"pageId":"security-status","part":"open","title":t("asec_title"),"active":"security-status","pageHeader":{"phTitle":t("asec_title"),"phSubtitle":t("asec_sub")}}));
            out += "\n";
            out += "\n";
            let en_gb = get(l,"lang").as_str()==Some("en"); let s = get(l,"s").clone();
            macro_rules! srow { ($id:expr, $label:expr, $value:expr, $tone:expr) => { out += &format!("\n  <tr data-sec=\"{}\"><th class=\"text-left\">{}</th><td><span class=\"ui-badge ui-badge--{}\">{}</span></td></tr>\n", esc(&json!($id)), esc(&json!($label)), esc(&json!($tone)), esc(&json!($value))); } }
            out += "\n";
            if truthy(get(l,"loadError")) || !truthy(&s) {
            out += "\n  <p class=\"ui-alert ui-alert--danger\">";
            out += &(te("admin_diagnostic_failed_log"));
            out += "</p>\n";
            } else {
            out += "\n<div class=\"space-y-6\">\n  ";
            if !get(&s,"missing").as_array().map_or(true,|a|a.is_empty()) {
            out += "\n  <p class=\"ui-alert ui-alert--danger\" data-launch=\"no\"><strong>";
            out += &(te("asec_launch_no"));
            out += "</strong> ";
            out += &(esc(&json!(get(&s,"missing").as_array().map(|a|a.iter().map(|x|text(x)).collect::<Vec<_>>().join(", ")).unwrap_or_default())));
            out += "</p>\n  ";
            } else {
            out += "\n  <p class=\"ui-alert ui-alert--success\" data-launch=\"yes\"><strong>";
            out += &(te("asec_launch_yes"));
            out += "</strong></p>\n  ";
            }
            out += "\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_server"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            srow!("production", "NODE_ENV = production", if truthy(get(&s,"production")) {t("asec_yes")} else {t("asec_no")}, if truthy(get(&s,"production")) {"success"} else {"danger"});
            out += "\n      ";
            srow!("session-secret", t("asec_session_secret"), if truthy(get(&s,"sessionSecretOk")) {"OK".into()} else {t("asec_weak")}, if truthy(get(&s,"sessionSecretOk")) {"success"} else {"danger"});
            out += "\n      ";
            if truthy(get(&s,"dbRoleWarning")) { srow!("db-role", "APP_DB_PASSWORD", text(get(&s,"dbRoleWarning")), "danger"); }
            out += "\n      ";
            srow!("client-ip", t("asec_client_ip"), text(get(get(&s,"proxy"),"ip")), "neutral");
            out += "\n      ";
            srow!("proxy-hops", "TRUST_PROXY_HOPS", text(get(get(&s,"proxy"),"hops")), "neutral");
            out += "\n      ";
            srow!("proxy-chain", t("asec_chain"), text(get(get(&s,"proxy"),"chain")), "neutral");
            out += "\n      ";
            srow!("media-store", t("asec_media"), if truthy(get(&s,"mediaStore")) {t("asec_on")} else {t("asec_disabled")}, if truthy(get(&s,"mediaStore")) {"danger"} else {"success"});
            out += "\n    </tbody></table>\n    <p class=\"text-xs u-text-2 mt-2\">";
            out += &(te("asec_ip_hint"));
            out += "</p>\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_env"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            for e in &get(&s,"env").as_array().cloned().unwrap_or_default() { srow!(&format!("env-{}",text(get(e,"name"))), format!("{}{}",text(get(e,"name")), if truthy(get(e,"required")) {String::new()} else {format!(" ({})",t("asec_optional"))}), if truthy(get(e,"ok")) {"OK"} else {"MISSING"}, if truthy(get(e,"ok")) {"success"} else if truthy(get(e,"required")) {"danger"} else {"warning"}); }
            out += "\n    </tbody></table>\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_keys"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            for k in &get(&s,"keys").as_array().cloned().unwrap_or_default() { srow!(&format!("key-{}",text(get(k,"name"))), text(get(k,"name")), if truthy(get(k,"set")) {t("asec_set")} else {t("asec_not_set")}, if truthy(get(k,"set")) {"success"} else {"warning"}); }
            out += "\n      ";
            srow!("stored-total", t("asec_stored_total"), text(get(get(&s,"stored"),"total")), "neutral");
            out += "\n      ";
            srow!("stored-session", t("asec_stored_session"), text(get(get(&s,"stored"),"onSession")), if js_num(Some(get(get(&s,"stored"),"onSession"))) > 0.0 {"warning"} else {"success"});
            out += "\n      ";
            srow!("stored-other", t("asec_stored_other"), text(get(get(&s,"stored"),"other")), if js_num(Some(get(get(&s,"stored"),"other"))) > 0.0 {"warning"} else {"success"});
            out += "\n      ";
            srow!("stored-unreadable", t("asec_stored_unreadable"), text(get(get(&s,"stored"),"unreadable")), if js_num(Some(get(get(&s,"stored"),"unreadable"))) > 0.0 {"danger"} else {"success"});
            out += "\n    </tbody></table>\n    <p class=\"text-xs u-text-2 mt-2\">";
            out += &(esc(&json!(t(if truthy(get(get(&s,"stored"),"ready")) {"asec_reenc_hint"} else {"asec_reenc_nokey"}))));
            out += "</p>\n    ";
            if truthy(get(l,"canManage")) && truthy(get(get(&s,"stored"),"ready")) && js_num(Some(get(get(&s,"stored"),"onSession"))) + js_num(Some(get(get(&s,"stored"),"other"))) > 0.0 {
            out += "\n    <form method=\"POST\" action=\"/admin/security-status/re-encrypt\" class=\"mt-3\" data-confirm=\"";
            out += &(te("asec_reenc_confirm"));
            out += "\">\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(te("asec_reenc_btn"));
            out += "</button>\n    </form>\n    ";
            }
            out += "\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_identity"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            if get(&s,"identity").as_array().map_or(true,|a|a.is_empty()) { srow!("identity-ok", t("asec_identity_dupes"), "OK", "success"); }
            out += "\n      ";
            for g in &get(&s,"identity").as_array().cloned().unwrap_or_default() {
            out += "\n      <tr data-sec=\"identity-";
            out += &(esc(get(g,"field")));
            out += "\"><th class=\"text-left\">";
            out += &(esc(&json!(t(&format!("asec_identity_{}",text(get(g,"field")))))));
            out += "</th>\n        <td>";
            for u in &get(g,"users").as_array().cloned().unwrap_or_default() {
            out += "<a class=\"u-brand hover:underline\" href=\"/admin/users/";
            out += &(esc(get(u,"id")));
            out += "\">";
            out += &(esc(get(u,"username")));
            out += " (#";
            out += &(esc(get(u,"id")));
            out += ")</a> ";
            }
            out += "</td></tr>\n      ";
            }
            out += "\n    </tbody></table>\n    <p class=\"text-xs u-text-2 mt-2\">";
            out += &(te("asec_identity_hint"));
            out += "</p>\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_callbacks"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            for c in &get(&s,"callbacks").as_array().cloned().unwrap_or_default() { srow!(&format!("cb-{}",text(get(c,"path")).rsplit('/').next().unwrap_or("")), text(get(c,"path")), if truthy(get(c,"enabled")) {t("asec_enabled")} else {format!("404 · {}",t(&format!("asec_why_{}",text(get(c,"reason")))))}, if truthy(get(c,"enabled")) {"success"} else {"neutral"}); }
            out += "\n      ";
            srow!("freshness", t("asec_freshness"), if truthy(get(&s,"freshnessOn")) {t("asec_on")} else {t("asec_off")}, if truthy(get(&s,"freshnessOn")) {"success"} else {"warning"});
            out += "\n    </tbody></table>\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_policy"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            srow!("hold", "post_reset_hold_hours", text(get(get(&s,"policy"),"holdHours")), if js_num(Some(get(get(&s,"policy"),"holdHours"))) > 0.0 {"success"} else {"neutral"});
            out += "\n      ";
            srow!("commission", "commission_enforcement_enabled", if truthy(get(get(&s,"policy"),"commissionOn")) {t("asec_on")} else {t("asec_off")}, "neutral");
            out += "\n    </tbody></table>\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_admins"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            srow!("admins-total", t("asec_admins_total"), text(get(get(&s,"admins"),"total")), "neutral");
            out += "\n      ";
            srow!("admins-legacy", t("asec_admins_legacy"), text(get(get(&s,"admins"),"legacy")), if js_num(Some(get(get(&s,"admins"),"legacy"))) > 0.0 {"warning"} else {"success"});
            out += "\n      ";
            srow!("admins-no-2fa", t("asec_admins_no2fa"), text(get(get(&s,"admins"),"without_2fa")), if js_num(Some(get(get(&s,"admins"),"without_2fa"))) > 0.0 {"danger"} else {"success"});
            out += "\n    </tbody></table>\n  </div>\n\n  <div class=\"ui-card p-6\">\n    <h3 class=\"font-semibold u-text-1 mb-3\">";
            out += &(te("asec_backup"));
            out += "</h3>\n    <table class=\"ui-table\"><tbody>\n      ";
            srow!("backup-at", t("asec_backup_last"), if truthy(get(get(&s,"backup"),"at")) {dhaka_locale(get(get(&s,"backup"),"at"),en_gb)} else {t("asec_never")}, if truthy(get(get(&s,"backup"),"at")) {"success"} else {"danger"});
            out += "\n      ";
            srow!("backup-encrypted", t("asec_backup_enc"), if get(get(&s,"backup"),"encrypted").is_null() {"—".into()} else if truthy(get(get(&s,"backup"),"encrypted")) {t("asec_yes")} else {t("asec_no")}, if get(get(&s,"backup"),"encrypted").is_null() {"neutral"} else if truthy(get(get(&s,"backup"),"encrypted")) {"success"} else {"danger"});
            out += "\n      ";
            srow!("backup-key", t("asec_backup_key"), if truthy(get(get(&s,"backup"),"keySet")) {t("asec_yes")} else {t("asec_no")}, if truthy(get(get(&s,"backup"),"keySet")) {"success"} else {"danger"});
            out += "\n    </tbody></table>\n  </div>\n</div>\n";
            }
            out += "\n";
            out += &admin_layout(root, l, lang, stamp, json!({"part":"close","__resolved":get(l,"__resolvedClose")}));
            out += "\n";
        }
        "admin-diagnostics" => {

            let r = if truthy(get(l,"report")) { get(l,"report").clone() } else { json!({}) };
            let checks = if truthy(get(&r,"checks")) { get(&r,"checks").clone() } else { json!({}) };
            let status_color = |s: &str| -> (&'static str,&'static str,&'static str,&'static str,&'static str) {
                match s {
                    "healthy" => ("u-bg-success-soft","u-border-success","u-success","u-bg-success-soft u-success","u-bg-success-soft u-success"),
                    "warning" => ("u-bg-warning-soft","u-border-warning","u-warning","u-bg-warning-soft u-warning","u-bg-warning-soft u-warning"),
                    _ => ("u-bg-danger-soft","u-border-danger","u-danger","u-bg-danger-soft u-danger","u-bg-danger-soft u-danger"),
                }
            };
            let status_label = |s: &Value| -> &'static str { match s.as_str() { Some("healthy")=>"Healthy", Some("warning")=>"Warning", _=>"Error" } };
            let drow = |label: &str, value: &str| -> String { format!("<div class=\"flex justify-between\"><span>{label}</span><span class=\"font-medium u-text-1\">{value}</span></div>") };
            let card = |title: &str, icon: &str, check: &Value, extra: &str| -> String {
                let c = if truthy(check) { check.clone() } else { json!({}) };
                let sc = status_color(if truthy(get(&c,"status")) { get(&c,"status").as_str().unwrap_or("") } else { "error" });
                format!("\n<div class=\"ui-card {} p-5\">\n  <div class=\"flex items-center justify-between mb-4\">\n    <div class=\"flex items-center gap-3\">\n      <span class=\"text-xl\">{icon}</span>\n      <span class=\"font-semibold u-text-1\">{title}</span>\n    </div>\n    <div class=\"flex items-center gap-2\">\n      <span class=\"w-2 h-2 rounded-full {} inline-block\"></span>\n      <span class=\"px-3 py-1 text-xs font-bold rounded-full {}\">{}</span>\n    </div>\n  </div>\n  <div class=\"space-y-1 text-sm u-text-2\">\n    {}\n    {}\n    {}\n  </div>\n</div>",
                    sc.1, sc.3, sc.4, status_label(get(&c,"status")),
                    if truthy(get(&c,"error")) { format!("<p class=\"u-danger text-xs\"><i class=\"fas fa-triangle-exclamation mr-1\"></i>{}</p>", text(get(&c,"error"))) } else { String::new() },
                    if truthy(get(&c,"note")) { format!("<p class=\"u-warning text-xs\"><i class=\"fas fa-circle-info mr-1\"></i>{}</p>", text(get(&c,"note"))) } else { String::new() },
                    extra)
            };
            let chk = |k: &str| if truthy(get(&checks,k)) { get(&checks,k).clone() } else { json!({}) };
            let (pg, redis, queue, email, mem, disk, up) = (chk("postgres"), chk("redis"), chk("queue"), chk("email"), chk("memory"), chk("disk"), chk("uptime"));
            let nn = |v: &Value, k: &str| v.get(k).is_some_and(|x| !x.is_null());
            let ms = |v: &Value, k: &str| format!("{} ms", text(get(v,k)));
            let mb = |v: &Value, k: &str| format!("{} MB", text(get(v,k)));
            let pg_extra = format!("{}{}", if nn(&pg,"latencyMs") { drow(&t("ap5_latency"), &ms(&pg,"latencyMs")) } else { String::new() },
                if nn(&pg,"userCount") { drow(&t("ap5_users"), &text(get(&pg,"userCount"))) } else { String::new() });
            let redis_extra = if nn(&redis,"latencyMs") { drow(&t("ap5_latency"), &ms(&redis,"latencyMs")) } else { String::new() };
            let queue_extra = format!("{}{}{}{}",
                if nn(&queue,"latencyMs") { drow(&t("ap5_latency"), &ms(&queue,"latencyMs")) } else { String::new() },
                if nn(&queue,"totalActive") { drow(&t("ap5_active_jobs"), &text(get(&queue,"totalActive"))) } else { String::new() },
                if nn(&queue,"totalWaiting") { drow(&t("ap5_waiting"), &text(get(&queue,"totalWaiting"))) } else { String::new() },
                if nn(&queue,"totalFailed") { drow(&t("ap5_failed"), &text(get(&queue,"totalFailed"))) } else { String::new() });
            let email_extra = format!("{}{}",
                if truthy(get(&email,"provider")) { drow(&t("ap5_provider"), &text(get(&email,"provider"))) } else { String::new() },
                if nn(&email,"latencyMs") { drow(&t("ap5_latency"), &ms(&email,"latencyMs")) } else { String::new() });
            let meter = |v: &Value| if nn(v,"usagePct") { format!("<meter class=\"ui-meter u-mt-2\" min=\"0\" max=\"100\" low=\"75\" high=\"90\" optimum=\"0\" value=\"{0}\" aria-label=\"{0}%\"></meter>", text(get(v,"usagePct"))) } else { String::new() };
            let mem_extra = format!("{}{}{}{}{}{}", meter(&mem),
                if nn(&mem,"usagePct") { drow(&t("ap5_ram_used"), &format!("{}%", text(get(&mem,"usagePct")))) } else { String::new() },
                if nn(&mem,"freeMB") { drow(&t("ap5_free"), &mb(&mem,"freeMB")) } else { String::new() },
                if nn(&mem,"totalMB") { drow(&t("ap5_total"), &mb(&mem,"totalMB")) } else { String::new() },
                if nn(&mem,"heapUsedMB") { drow(&t("ap5_heap_used"), &mb(&mem,"heapUsedMB")) } else { String::new() },
                if nn(&mem,"rssMB") { drow("RSS", &mb(&mem,"rssMB")) } else { String::new() });
            let disk_extra = format!("{}{}{}{}{}", meter(&disk),
                if nn(&disk,"usagePct") { drow(&t("ap5_used"), &format!("{}%", text(get(&disk,"usagePct")))) } else { String::new() },
                if nn(&disk,"usedMB") { drow(&t("ap5_used_space"), &mb(&disk,"usedMB")) } else { String::new() },
                if nn(&disk,"availMB") { drow(&t("ap5_available"), &mb(&disk,"availMB")) } else { String::new() },
                if nn(&disk,"totalMB") { drow(&t("ap5_total"), &mb(&disk,"totalMB")) } else { String::new() });
            let up_extra = format!("{}{}{}{}{}",
                if truthy(get(&up,"appUptime")) { drow(&t("ap5_app_uptime"), &text(get(&up,"appUptime"))) } else { String::new() },
                if truthy(get(&up,"sysUptime")) { drow(&t("ap5_system_uptime"), &text(get(&up,"sysUptime"))) } else { String::new() },
                if truthy(get(&up,"nodeVersion")) { drow("Node.js", &text(get(&up,"nodeVersion"))) } else { String::new() },
                if truthy(get(&up,"cpus")) { drow(&t("ap5_cpus"), &text(get(&up,"cpus"))) } else { String::new() },
                if truthy(get(&up,"pid")) { drow("PID", &text(get(&up,"pid"))) } else { String::new() });
            let overall_badge = status_color(if truthy(get(&r,"overall")) { get(&r,"overall").as_str().unwrap_or("") } else { "error" }).4;
            let ts = if truthy(get(&r,"timestamp")) { gb_bn(r.get("timestamp"), get(l,"lang").as_str()==Some("en")) } else { String::new() };
            let mut body = String::new();
            body += "\n<div class=\"max-w-6xl mx-auto\" id=\"diagnostics-root\">\n  <!-- Header -->\n  <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n    <div>\n      <p class=\"u-text-2 text-sm mt-1\">";
            body += &(t("adg_diag_last_check"));
            body += " <span id=\"ts\">";
            body += &(ts.clone());
            body += "</span></p>\n    </div>\n    <div class=\"flex gap-3 items-center\">\n      <span id=\"overall-badge\" class=\"px-4 py-1.5 text-sm font-bold rounded-full ";
            body += &(overall_badge.to_string());
            body += "\">\n        ";
            body += &(status_label(get(&r,"overall")).to_string());
            body += "\n      </span>\n      <button data-diagnostics-refresh class=\"ui-btn ui-btn--primary gap-2\">\n        <i class=\"fas fa-rotate-right\" id=\"refresh-icon\"></i> ";
            body += &(t("adg_diag_refresh"));
            body += "\n      </button>\n    </div>\n  </div>\n\n  <!-- Cards Grid -->\n  <div class=\"grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4\" id=\"cards-grid\">\n    ";
            body += &(card("PostgreSQL","🐘",&pg,&pg_extra));
            body += "\n    ";
            body += &(card("Redis","⚡",&redis,&redis_extra));
            body += "\n    ";
            body += &(card(&t("ap5_queue_system"),"📋",&queue,&queue_extra));
            body += "\n    ";
            body += &(card(&t("ap5_email_service"),"📧",&email,&email_extra));
            body += "\n    ";
            body += &(card(&t("ap5_memory"),"🧠",&mem,&mem_extra));
            body += "\n    ";
            body += &(card(&t("ap5_disk_space"),"💾",&disk,&disk_extra));
            body += "\n    ";
            body += &(card(&t("ap5_uptime_runtime"),"⏱️",&up,&up_extra));
            body += "\n  </div>\n\n  <!-- Endpoint Info -->\n  <div class=\"mt-8 u-bg-subtle u-r-card p-5 border u-border\">\n    <p class=\"text-xs font-semibold u-text-2 uppercase mb-3\">";
            body += &(t("ap5_monitoring_endpoints"));
            body += "</p>\n    <div class=\"flex flex-wrap gap-3\">\n      <a href=\"/health\" target=\"_blank\" class=\"ui-btn ui-btn--secondary ui-btn--sm font-mono\">GET /health</a>\n      <a href=\"/ready\"  target=\"_blank\" class=\"ui-btn ui-btn--secondary ui-btn--sm font-mono\">GET /ready</a>\n      <a href=\"/admin/diagnostics/json\" target=\"_blank\" class=\"ui-btn ui-btn--secondary ui-btn--sm font-mono\">GET /admin/diagnostics/json</a>\n    </div>\n  </div>\n</div>\n\n<script src=\"/js/views/admin-diagnostics.js\"></script>\n";
            out += "\n";
            out += &admin_layout(root, l, lang, stamp, json!({"pageId":"diagnostics","title":t("ap5_system_diagnostics"),"active":"diagnostics","body":body}));
            out += "\n";
        }
        "admin-tickets" => {

            let csrf = esc_html_q(&json!(or(get(l,"csrfToken"),"")));
            let status_pill = |s: &Value| -> String {
                let cls = match s.as_str() {
                    Some("paid") | Some("on_sale") => "u-bg-success-soft u-success u-border-success",
                    Some("reserved") => "u-bg-warning-soft u-warning u-border-warning",
                    Some("refunded") => "u-bg-danger-soft u-danger u-border-danger",
                    _ => "u-bg-subtle u-text-2 u-border",
                };
                format!("<span class=\"px-2 py-0.5 rounded-full text-xs border {cls}\">{}</span>", esc_html_q(&json!(or(s,""))))
            };
            let alerts = |key: &str, cls: &str| -> String {
                get(l,key).as_array().map(|a| a.iter().map(|m| format!("<div class=\"ui-alert ui-alert--{cls} mb-4\">{}</div>", esc_html_q(m))).collect::<String>()).unwrap_or_default()
            };
            let events = get(l,"events").as_array().cloned().unwrap_or_default();
            let mut events_html = String::new();
            if !events.is_empty() {
                for e in &events { let mut ev_html = String::new();
            ev_html += "\n    <div class=\"ui-card p-5\">\n      <div class=\"flex items-start justify-between gap-4\">\n        <div>\n          <div class=\"font-medium u-text-1\">";
            ev_html += &(esc_html_q(get(e,"title")));
            ev_html += " ";
            ev_html += &(status_pill(get(e,"status")));
            ev_html += "</div>\n          <div class=\"text-xs u-text-2 mt-1\">\n            ";
            ev_html += &(esc_html_q(&json!(or(get(e,"competition"),""))));
            ev_html += " · ";
            ev_html += &(esc_html_q(&json!(or(get(e,"venue"),""))));
            ev_html += " · ";
            ev_html += &(esc_html_q(&json!(dt_gb(get(e,"event_date")))));
            ev_html += "\n          </div>\n          <div class=\"text-xs u-text-2 mt-1\">\n            ";
            ev_html += &(esc_html_q(&json!(t("adm_tk_inventory"))));
            ev_html += ": <strong>";
            ev_html += &(string_of(e.get("sold_qty")));
            ev_html += "</strong> / ";
            ev_html += &(string_of(e.get("total_qty")));
            ev_html += " ";
            ev_html += &(esc_html_q(&json!(t("adm_tk_sold"))));
            ev_html += "\n          </div>\n        </div>\n        <form method=\"POST\" action=\"/admin/tickets/events/";
            ev_html += &(string_of(e.get("id")));
            ev_html += "/status\" class=\"flex items-center gap-2\">\n          <input type=\"hidden\" name=\"_csrf\" value=\"";
            ev_html += &(csrf.clone());
            ev_html += "\">\n          <select name=\"status\" class=\"ui-select\">\n            <option value=\"on_sale\" ";
            ev_html += &(if get(e,"status").as_str()==Some("on_sale") {"selected".into()} else {String::new()});
            ev_html += ">on_sale</option>\n            <option value=\"paused\" ";
            ev_html += &(if get(e,"status").as_str()==Some("paused") {"selected".into()} else {String::new()});
            ev_html += ">";
            ev_html += &(t("ap5_paused"));
            ev_html += "</option>\n            <option value=\"closed\" ";
            ev_html += &(if get(e,"status").as_str()==Some("closed") {"selected".into()} else {String::new()});
            ev_html += ">";
            ev_html += &(t("ap5_closed"));
            ev_html += "</option>\n          </select>\n          <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">";
            ev_html += &(t("ap5_save"));
            ev_html += "</button>\n        </form>\n      </div>\n\n      <form method=\"POST\" action=\"/admin/tickets/events/";
            ev_html += &(string_of(e.get("id")));
            ev_html += "/categories\" class=\"grid grid-cols-2 md:grid-cols-5 gap-2 mt-4 pt-4 border-t u-border\">\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
            ev_html += &(csrf.clone());
            ev_html += "\">\n        <input name=\"name\" required placeholder=\"";
            ev_html += &(t("ap5_category_2"));
            ev_html += "\" class=\"ui-input\">\n        <input name=\"price\" required type=\"number\" step=\"0.01\" min=\"0\" placeholder=\"";
            ev_html += &(t("ap5_price"));
            ev_html += "\" class=\"ui-input\">\n        <input name=\"total_qty\" required type=\"number\" min=\"1\" placeholder=\"";
            ev_html += &(t("ap5_qty_2"));
            ev_html += "\" class=\"ui-input\">\n        <input name=\"max_per_user\" type=\"number\" min=\"1\" value=\"4\" placeholder=\"";
            ev_html += &(t("ap5_max_user"));
            ev_html += "\" class=\"ui-input\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--sm\">";
            ev_html += &(t("ap5_add_tier"));
            ev_html += "</button>\n      </form>\n    </div>";
                    events_html += &ev_html; }
            } else {
                events_html = format!("<div class=\"ui-card px-4 py-10 text-center text-sm\">{}</div>", esc_html_q(&json!(t("adm_tk_no_events"))));
            }
            let orders = get(l,"orders").as_array().cloned().unwrap_or_default();
            let mut orders_html = String::new();
            if !orders.is_empty() {
                for o in &orders { let mut od_html = String::new();
            od_html += "\n        <tr class=\"\">\n          <td class=\"font-mono u-mono\">";
            od_html += &(esc_html_q(get(o,"order_ref")));
            od_html += "</td>\n          <td class=\"\">";
            od_html += &(esc_html_q(get(o,"username")));
            od_html += "</td>\n          <td class=\"\">";
            od_html += &(esc_html_q(get(o,"title")));
            od_html += "</td>\n          <td class=\"text-right is-right\">";
            od_html += &(string_of(o.get("qty")));
            od_html += "</td>\n          <td class=\"text-right is-right\">৳ ";
            od_html += &(locale_num(o.get("total"), true));
            od_html += "</td>\n          <td class=\"\">";
            od_html += &(status_pill(get(o,"status")));
            od_html += "</td>\n          <td class=\"is-muted\">";
            od_html += &(esc_html_q(&json!(dt_gb(get(o,"created_at")))));
            od_html += "</td>\n          <td class=\"text-right is-right\">\n            ";
            od_html += &(if get(o,"status").as_str()==Some("paid") { let mut rf_html = String::new(); rf_html += "\n            <form method=\"POST\" action=\"/admin/tickets/orders/"; rf_html += &(string_of(o.get("id"))); rf_html += "/refund\">\n              <input type=\"hidden\" name=\"_csrf\" value=\""; rf_html += &(csrf.clone()); rf_html += "\">\n              <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">"; rf_html += &(t("ap5_refund")); rf_html += "</button>\n            </form>"; rf_html } else { String::new() });
            od_html += "\n          </td>\n        </tr>";
                    orders_html += &od_html; }
            } else {
                orders_html = format!("<tr><td colspan=\"8\" class=\"text-center is-center is-muted\">{}</td></tr>", esc_html_q(&json!(t("adm_tk_no_orders"))));
            }
            let mut body = String::new();
            body += "\n<div class=\"max-w-7xl mx-auto\">\n\n  ";
            body += &(alerts("success","success"));
            body += "\n  ";
            body += &(alerts("error","danger"));
            body += "\n  ";
            body += &(if truthy(get(l,"loadError")) { format!("<div class=\"ui-alert ui-alert--warning mb-4\">{}</div>", esc_html_q(&json!(t("adm_load_failed")))) } else { String::new() });
            body += "\n\n  <p class=\"text-sm u-text-2 mb-6\">\n    ";
            body += &(esc_html_q(&json!(t("adm_tk_intro"))));
            body += "\n  </p>\n\n  <!-- new event -->\n  <div class=\"ui-card p-5 mb-8\">\n    <h2 class=\"text-sm font-semibold u-text-1 mb-4\">";
            body += &(esc_html_q(&json!(t("adm_tk_new_event"))));
            body += "</h2>\n    <form method=\"POST\" action=\"/admin/tickets/events\" class=\"grid grid-cols-1 md:grid-cols-3 gap-3\">\n      <input type=\"hidden\" name=\"_csrf\" value=\"";
            body += &(csrf.clone());
            body += "\">\n      <input name=\"title\" required placeholder=\"";
            body += &(t("ap5_title"));
            body += "\" class=\"ui-input\">\n      <input name=\"competition\" placeholder=\"";
            body += &(t("ap5_competition"));
            body += "\" class=\"ui-input\">\n      <input name=\"event_date\" type=\"datetime-local\" required class=\"ui-input\">\n      <input name=\"home_team\" placeholder=\"";
            body += &(t("ap5_home_team"));
            body += "\" class=\"ui-input\">\n      <input name=\"away_team\" placeholder=\"";
            body += &(t("ap5_away_team"));
            body += "\" class=\"ui-input\">\n      <input name=\"venue\" placeholder=\"";
            body += &(t("ap5_venue"));
            body += "\" class=\"ui-input\">\n      <input name=\"city\" placeholder=\"";
            body += &(t("ap5_city"));
            body += "\" class=\"ui-input\">\n      <input name=\"country\" placeholder=\"";
            body += &(t("ap5_country"));
            body += "\" class=\"ui-input\">\n      <input name=\"banner_url\" placeholder=\"";
            body += &(t("ap5_banner_url"));
            body += "\" class=\"ui-input\">\n      <div class=\"md:col-span-3\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            body += &(t("ap5_create_event"));
            body += "</button>\n      </div>\n    </form>\n  </div>\n\n  <!-- event list -->\n  <h2 class=\"text-sm font-semibold u-text-1 mb-3\">";
            body += &(t("ap5_events"));
            body += "</h2>\n  <div class=\"space-y-4 mb-10\">\n    ";
            body += &(events_html.clone());
            body += "\n  </div>\n\n  <!-- orders -->\n  <h2 class=\"text-sm font-semibold u-text-1 mb-3\">";
            body += &(t("ap5_orders"));
            body += "</h2>\n  <div class=\"ui-card overflow-x-auto\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead class=\"is-muted\">\n        <tr>\n          <th class=\"text-left\">";
            body += &(t("ap5_ref"));
            body += "</th>\n          <th class=\"text-left\">";
            body += &(t("ap5_user"));
            body += "</th>\n          <th class=\"text-left\">";
            body += &(t("ap5_event"));
            body += "</th>\n          <th class=\"text-right is-right\">";
            body += &(t("ap5_qty"));
            body += "</th>\n          <th class=\"text-right is-right\">";
            body += &(t("ap5_total"));
            body += "</th>\n          <th class=\"text-left\">";
            body += &(t("ap5_status"));
            body += "</th>\n          <th class=\"text-left\">";
            body += &(t("ap5_created"));
            body += "</th>\n          <th class=\"text-right is-right\"></th>\n        </tr>\n      </thead>\n      <tbody>\n        ";
            body += &(orders_html.clone());
            body += "\n      </tbody>\n    </table>\n  </div>\n\n</div>\n";
            out += "\n";
            out += &admin_layout(root, l, lang, stamp, json!({"pageId":"tickets","title":t("ap5_event_tickets"),"active":"tickets","body":body}));
            out += "\n";
        }
        "admin-markets" => {

            let mkt = get(l,"match").clone();
            let markets = get(l,"markets").as_array().cloned().unwrap_or_default();
            let has_markets = truthy(get(l,"markets"));
            let title = if truthy(&mkt) { format!("{} vs {}", string_of(mkt.get("team_a")), string_of(mkt.get("team_b"))) } else { "Markets".into() };
            out += &admin_layout(root, l, lang, stamp, json!({"pageId":"markets","part":"open","title":title,"active":"matches",
                "pageHeader":{"phTitle": if truthy(&mkt) { json!(title) } else { json!(t("amk_title")) },
                              "phSubtitle": if truthy(&mkt) { json!(or(get(&mkt,"sport"),"Cricket")) } else { json!(t("amk_sub")) }}}));

            out += "\n  \n  \n    \n  \n\n  <main class=\"flex-1\">\n    <!-- Back + Actions -->\n    <div class=\"flex items-center justify-between mb-6\">\n      <a href=\"/admin/matches\" \n         class=\"ui-btn ui-btn--primary w-10 h-10\">\n        <i class=\"fas fa-arrow-left\"></i>\n      </a>\n      <button data-markets-export \n              class=\"ui-btn ui-btn--primary gap-2\">\n        <i class=\"fas fa-download\"></i>\n        <span>";
            out += &(te("admin_btn_export"));
            out += "</span>\n      </button>\n    </div>\n\n    <!-- Quick Stats -->\n    <div class=\"grid grid-cols-2 md:grid-cols-4 gap-4 mb-6\">\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex justify-between items-start\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
            out += &(te("admin_stat_total_markets"));
            out += "</p>\n            <p class=\"text-3xl font-bold u-text-1 mt-1\">";
            out += &(esc(&json!(if has_markets { markets.len() } else { 0 })));
            out += "</p>\n          </div>\n          <i class=\"fas fa-chart-line u-warning text-3xl mt-1\"></i>\n        </div>\n      </div>\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex justify-between items-start\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
            out += &(te("admin_stat_open_markets"));
            out += "</p>\n            <p class=\"text-3xl font-bold u-success mt-1\">";
            out += &(esc(&json!(if has_markets { markets.iter().filter(|m| get(m,"status").as_str()==Some("open")).count() } else { 0 })));
            out += "</p>\n          </div>\n          <i class=\"fas fa-unlock u-success text-3xl mt-1\"></i>\n        </div>\n      </div>\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex justify-between items-start\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
            out += &(te("admin_status_settled"));
            out += "</p>\n            <p class=\"text-3xl font-bold u-text-2 mt-1\">";
            out += &(esc(&json!(if has_markets { markets.iter().filter(|m| get(m,"status").as_str()==Some("settled")).count() } else { 0 })));
            out += "</p>\n          </div>\n          <i class=\"fas fa-check-double u-text-2 text-3xl mt-1\"></i>\n        </div>\n      </div>\n      <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-5 u-on-brand\">\n        <div class=\"flex justify-between items-start\">\n          <div>\n            <p class=\"u-text-2 text-sm\">";
            out += &(te("admin_status_suspended"));
            out += "</p>\n            <p class=\"text-3xl font-bold u-warning mt-1\">";
            out += &(esc(&json!(if has_markets { markets.iter().filter(|m| get(m,"status").as_str()==Some("suspended")).count() } else { 0 })));
            out += "</p>\n          </div>\n          <i class=\"fas fa-pause-circle u-warning text-3xl mt-1\"></i>\n        </div>\n      </div>\n    </div>\n\n    <!-- Add / Update Market Form -->\n    <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-6 mb-6 u-on-brand\">\n      <h3 class=\"text-lg font-semibold u-text-1 mb-4 flex items-center gap-2\">\n        <i class=\"fas fa-plus-circle u-warning\"></i> ";
            out += &(te("admin_market_create_update"));
            out += "\n      </h3>\n      \n      <form action=\"/admin/markets/update\" method=\"POST\" class=\"grid grid-cols-1 md:grid-cols-5 gap-4\">\n        <input type=\"hidden\" name=\"match_id\" value=\"";
            out += &(esc(&json!(if truthy(&mkt) { get(&mkt,"id").clone() } else { json!("") })));
            out += "\">\n        \n        <div class=\"md:col-span-1\">\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_col_market_type"));
            out += "</label>\n          <input type=\"text\" name=\"type\" placeholder=\"match_winner\" required \n                 class=\"ui-input w-full\">\n        </div>\n        <div class=\"md:col-span-2\">\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_field_market_name_runner"));
            out += "</label>\n          <input type=\"text\" name=\"name\" placeholder=\"";
            out += &(te("admin_ph_team_a_win"));
            out += "\" required \n                 class=\"ui-input w-full\">\n        </div>\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_col_odds"));
            out += "</label>\n          <input type=\"number\" step=\"0.01\" name=\"odds\" placeholder=\"1.85\" required \n                 class=\"ui-input w-full\">\n        </div>\n        <div class=\"flex items-end\">\n          <button type=\"submit\" \n                  class=\"ui-btn ui-btn--soft-warning active:scale-[0.985] ui-btn--block\">\n            ";
            out += &(te("admin_btn_save_market"));
            out += "\n          </button>\n        </div>\n      </form>\n    </div>\n\n    ";
            if truthy(&mkt) && or(get(&mkt,"sport"),"").to_lowercase()=="cricket" {
            out += "\n    <!-- Cricket quick-create template -->\n    <div class=\"u-bg-brand-grad border u-border-brand u-r-card p-6 mb-6 u-on-brand\">\n      <h3 class=\"text-lg font-semibold u-text-1 mb-2 flex items-center gap-2\">\n        <i class=\"fas fa-baseball-ball u-warning\"></i> ";
            out += &(te("admin_cricket_tpl_title"));
            out += "\n      </h3>\n      <p class=\"text-xs u-text-2 mb-4\">";
            out += &(te("admin_cricket_tpl_hint"));
            out += "</p>\n\n      <form action=\"/admin/markets/";
            out += &(esc(get(&mkt,"id")));
            out += "/cricket-template\" method=\"POST\" class=\"grid grid-cols-2 md:grid-cols-4 gap-4\">\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_home_odds"));
            out += "</label>\n          <input type=\"number\" step=\"0.01\" min=\"1.01\" name=\"home_odds\" class=\"ui-input w-full\">\n        </div>\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_away_odds"));
            out += "</label>\n          <input type=\"number\" step=\"0.01\" min=\"1.01\" name=\"away_odds\" class=\"ui-input w-full\">\n        </div>\n        <div class=\"hidden md:block md:col-span-2\"></div>\n\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_runs_line"));
            out += "</label>\n          <input type=\"number\" step=\"0.5\" min=\"0.5\" name=\"runs_line\" class=\"ui-input w-full\">\n        </div>\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_wickets_line"));
            out += "</label>\n          <input type=\"number\" step=\"0.5\" min=\"0.5\" name=\"wickets_line\" class=\"ui-input w-full\">\n        </div>\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_overs_line"));
            out += "</label>\n          <input type=\"number\" step=\"0.5\" min=\"0.5\" name=\"overs_line\" class=\"ui-input w-full\">\n        </div>\n        <div class=\"hidden md:block\"></div>\n\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_over_odds"));
            out += "</label>\n          <input type=\"number\" step=\"0.01\" min=\"1.01\" name=\"over_odds\" class=\"ui-input w-full\">\n        </div>\n        <div>\n          <label class=\"text-xs u-text-2 block mb-1.5\">";
            out += &(te("admin_cricket_tpl_under_odds"));
            out += "</label>\n          <input type=\"number\" step=\"0.01\" min=\"1.01\" name=\"under_odds\" class=\"ui-input w-full\">\n        </div>\n        <label class=\"col-span-2 flex items-center gap-2 text-sm u-text-2 self-end pb-3\">\n          <input type=\"checkbox\" name=\"open_now\" value=\"1\"> ";
            out += &(te("admin_cricket_tpl_open_now"));
            out += "\n        </label>\n\n        <div class=\"col-span-2 md:col-span-4\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--soft-warning active:scale-[0.985] ui-btn--block\">\n            ";
            out += &(te("admin_cricket_tpl_btn"));
            out += "\n          </button>\n        </div>\n      </form>\n    </div>\n    ";
            }
            out += "\n\n    <!-- Markets Table -->\n    <div class=\"u-bg-brand-grad u-r-card border u-border-brand overflow-x-auto u-on-brand\">\n      <div class=\"px-6 py-4 border-b u-border-brand flex items-center justify-between\">\n        <h3 class=\"font-semibold u-text-1\">";
            out += &(te("admin_active_markets"));
            out += "</h3>\n        <span class=\"text-xs px-3 py-1 u-bg-brand-grad rounded-full u-text-2 u-on-brand\">";
            out += &(esc(&json!(if has_markets { markets.len() } else { 0 })));
            out += " total</span>\n      </div>\n      \n      <table class=\"ui-table ui-table--cards\" id=\"marketsTable\">\n        <thead class=\"\">\n          <tr class=\"is-muted\">\n            <th class=\"text-left font-normal\">";
            out += &(te("admin_col_market_runner"));
            out += "</th>\n            <th class=\"text-center font-normal is-center\">";
            out += &(te("admin_col_type"));
            out += "</th>\n            <th class=\"text-center font-normal is-center\">";
            out += &(te("admin_col_odds"));
            out += "</th>\n            <th class=\"text-center font-normal is-center\">";
            out += &(te("admin_col_status"));
            out += "</th>\n            <th class=\"text-center font-normal is-center\">";
            out += &(te("admin_col_actions"));
            out += "</th>\n          </tr>\n        </thead>\n        <tbody class=\"divide-y u-divide is-muted\">\n          ";
            if has_markets && !markets.is_empty() {
            out += "\n            ";
            for m in &markets { let runners = get(m,"runners").as_array().cloned().unwrap_or_default();
            out += "\n            <tr class=\"\">\n              <td class=\"\">\n                <div class=\"font-medium u-text-1\">";
            out += &(esc(get(m,"name")));
            out += "</div>\n              </td>\n              <td class=\"text-center is-center\">\n                <span class=\"px-3 py-1 text-xs rounded-full u-bg-brand-grad u-on-brand\">";
            out += &(esc(get(m,"type")));
            out += "</span>\n              </td>\n              <td class=\"text-center is-center\">\n                ";
            let editable = truthy(&mkt) && !truthy(get(&mkt,"provider")) && !matches!(get(m,"status").as_str(), Some("settled")|Some("void")) && !runners.is_empty();
            out += "\n                ";
            if editable {
            out += "\n                <form action=\"/admin/markets/";
            out += &(esc(get(m,"id")));
            out += "/odds\" method=\"POST\" class=\"flex flex-wrap justify-center items-end gap-2\">\n                  ";
            for r in &runners {
            out += "\n                  <label class=\"text-xs u-text-2\">";
            out += &(esc(get(r,"label")));
            out += "\n                    <input type=\"number\" step=\"0.01\" min=\"1.01\" required name=\"odd_";
            out += &(esc(get(r,"key")));
            out += "\" value=\"";
            out += &(esc(&json!(if r.get("odd").is_none_or(|x| x.is_null()) { json!("") } else { get(r,"odd").clone() })));
            out += "\" class=\"ui-input w-24 block\">\n                  </label>\n                  ";
            }
            out += "\n                  <button type=\"submit\" class=\"ui-btn ui-btn--soft-warning ui-btn--sm\">";
            out += &(te("admin_btn_save_odds"));
            out += "</button>\n                </form>\n                ";
            } else {
            out += "\n                <span class=\"font-mono font-semibold u-warning\">";
            out += &(esc(&json!(runners.iter().map(|r| format!("{}{}", if get(r,"key").as_str()==Some("") { String::new() } else { format!("{} ", string_of(r.get("label"))) }, if r.get("odd").is_none_or(|x| x.is_null()) { "—".into() } else { string_of(r.get("odd")) })).collect::<Vec<_>>().join(" · "))));
            out += "</span>\n                ";
            }
            out += "\n              </td>\n              <td class=\"text-center is-center\">\n                ";
            if get(m,"status").as_str()==Some("open") {
            out += "\n                  <span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_status_open"));
            out += "</span>\n                ";
            } else if get(m,"status").as_str()==Some("settled") {
            out += "\n                  <span class=\"ui-badge ui-badge--neutral\">";
            out += &(te("admin_status_settled"));
            out += "</span>\n                ";
            } else if matches!(get(m,"status").as_str(), Some("closed")|Some("void")) {
            out += "\n                  <span class=\"ui-badge ui-badge--neutral\">";
            out += &(esc(&json!(t(if get(m,"status").as_str()==Some("void") {"admin_status_void"} else {"admin_status_closed"}))));
            out += "</span>\n                ";
            } else {
            out += "\n                  <span class=\"ui-badge ui-badge--warning\">";
            out += &(te("admin_status_suspended"));
            out += "</span>\n                ";
            }
            out += "\n              </td>\n              <td class=\"\">\n                <div class=\"flex justify-center gap-2\">\n                  ";
            let live = !matches!(get(m,"status").as_str(), Some("settled")|Some("void"));
            out += "\n                  ";
            if live {
            out += "\n                  <form action=\"/admin/markets/";
            out += &(esc(get(m,"id")));
            out += "/toggle\" method=\"POST\">\n                    <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--sm\">\n                      ";
            out += &(esc(&json!(if get(m,"status").as_str()==Some("open") {"Suspend"} else {"Open"})));
            out += "\n                    </button>\n                  </form>\n                  ";
            }
            out += "\n                  \n                  ";
            if live {
            out += "\n                  <button data-settle-id=\"";
            out += &(esc(get(m,"id")));
            out += "\" data-settle-name=\"";
            out += &(esc(get(m,"name")));
            out += "\" data-settle-runners=\"";
            out += &(esc(&json!(if get(m,"odds").is_object() { get(m,"odds").as_object().unwrap().keys().cloned().collect::<Vec<_>>().join(",") } else if get(m,"type").as_str()==Some("bookmaker") { "0,1".into() } else { String::new() })));
            out += "\" \n                          class=\"ui-btn ui-btn--soft-success ui-btn--sm gap-1\">\n                    <i class=\"fas fa-check\"></i>\n                    <span>";
            out += &(te("admin_btn_settle"));
            out += "</span>\n                  </button>\n                  ";
            }
            out += "\n                  ";
            if live {
            out += "\n                  <form action=\"/admin/markets/";
            out += &(esc(get(m,"id")));
            out += "/void\" method=\"POST\" data-confirm=\"";
            out += &(te("admin_confirm_void_market"));
            out += "\">\n                    <button type=\"submit\" class=\"ui-btn ui-btn--soft-warning ui-btn--sm gap-1\">\n                      <i class=\"fas fa-undo\"></i><span>";
            out += &(te("admin_btn_void_market"));
            out += "</span>\n                    </button>\n                  </form>\n                  ";
            }
            out += "\n                </div>\n              </td>\n            </tr>\n            ";
            }
            out += "\n          ";
            } else {
            out += "\n            <tr>\n              <td colspan=\"5\" class=\"text-center is-center is-muted\">\n                <i class=\"fas fa-inbox text-4xl mb-3 block\"></i>\n                ";
            out += &(te("admin_empty_markets"));
            out += "\n              </td>\n            </tr>\n          ";
            }
            out += "\n        </tbody>\n      </table>\n    </div>\n\n    <!-- Settle Market Modal -->\n    <div id=\"settle-modal\" class=\"ui-modal-overlay\" data-ui-modal hidden>\n      <div class=\"ui-modal p-8\" role=\"dialog\" aria-modal=\"true\">\n        <h3 class=\"text-xl font-bold u-text-1 mb-2\">";
            out += &(te("admin_settle_market_heading"));
            out += "</h3>\n        <p id=\"settle-market-name\" class=\"u-text-2 mb-6 text-sm\"></p>\n        \n        <form id=\"settle-form\" method=\"POST\">\n          <div class=\"mb-5\">\n            <label class=\"text-sm u-text-2 block mb-1.5\">";
            out += &(te("admin_field_winning_runner"));
            out += "</label>\n            <input type=\"text\" name=\"winning_runner\" id=\"settle-runner\" list=\"settle-runner-list\" required autocomplete=\"off\" placeholder=\"";
            out += &(te("admin_ph_eg_team_a"));
            out += "\" \n                   class=\"ui-input w-full\">\n            <datalist id=\"settle-runner-list\"></datalist>\n            <p id=\"settle-runner-hint\" class=\"text-xs u-text-2 mt-1.5\"></p>\n          </div>\n          \n          <div class=\"flex gap-3\">\n            <button type=\"button\" data-settle-cancel \n                    class=\"ui-btn ui-btn--primary flex-1\">";
            out += &(te("admin_btn_cancel"));
            out += "</button>\n            <button type=\"submit\" \n                    class=\"ui-btn ui-btn--soft-success flex-1\">";
            out += &(te("admin_btn_settle_payout"));
            out += "</button>\n          </div>\n        </form>\n      </div>\n    </div>\n\n<script src=\"/js/views/admin-markets.js\"></script>\n  </main>\n  \n";
            out += &admin_layout(root, l, lang, stamp, json!({"part":"close","__resolved":get(l,"__resolvedClose")}));
            out += "\n";
        }
        "admin-dashboard" => {

            let s = if truthy(get(l,"stats")) { get(l,"stats").clone() } else { json!({}) };
            let user_v = get(l,"user");
            let name = if truthy(user_v) && truthy(get(user_v,"full_name")) { text(get(user_v,"full_name")) }
                else if truthy(user_v) && truthy(get(user_v,"username")) { text(get(user_v,"username")) } else { "Admin".into() };
            let dhaka_now = now_ms() as i64 + 6*3_600_000;
            let hour = ymd_hms(dhaka_now).3;
            let greet_key = if hour < 5 { "adash_greet_night" } else if hour < 12 { "adash_greet_morning" } else if hour < 16 { "adash_greet_noon" } else if hour < 19 { "adash_greet_afternoon" } else { "adash_greet_evening" };
            let today_str = long_day(dhaka_now, lang=="en");
            let tr = get(l,"revenueTrend").as_array().cloned().unwrap_or_default();
            let dr = get(l,"dateRange").clone();
            let dr_to = text(get(&dr,"to")); let dr_from = text(get(&dr,"from"));
            let today_iso = if !tr.is_empty() { ui_str("isoDay", json!([get(&tr[tr.len()-1],"day")])) } else { dr_to.clone() };
            let shift = |days: i64| -> String {
                let base = if truthy(get(&dr,"to")) { dr_to.clone() } else { today_iso.clone() };
                match parse_iso_ms(&format!("{base}T12:00:00Z")) {
                    Some(ms) => { let (y,m,d,..) = ymd_hms(ms - days*86_400_000); format!("{y:04}-{m:02}-{d:02}") }
                    None => "Invalid Date".into(),
                }
            };
            let span = match (parse_iso_ms(&format!("{dr_to}T12:00:00Z")), parse_iso_ms(&format!("{dr_from}T12:00:00Z"))) {
                (Some(a), Some(c)) => ((a-c) as f64/864e5).round() as i64 + 1, _ => 0 };
            let ranges: Vec<(String,String,bool)> = vec![
                (t("aui_range_today"), format!("/admin?from={dr_to}&to={dr_to}"), span==1),
                (t("aui_range_7d"), format!("/admin?from={}&to={dr_to}", shift(6)), span==7),
                (t("aui_range_30d"), format!("/admin?from={}&to={dr_to}", shift(29)), span==30),
            ];
            let custom_range = !ranges.iter().any(|r| r.2);
            let (by,bm,bd,..) = ymd_hms(dhaka_now);
            let bd_today = format!("{by:04}-{bm:02}-{bd:02}");
            let last = tr.last().cloned();
            let prev = match &last { Some(x) if ui_str("isoDay", json!([get(x,"day")]))==bd_today && tr.len()>=2 => Some(tr[tr.len()-2].clone()), _ => None };
            let dep_delta = prev.as_ref().map(|p| ui_call("pctDelta", json!([get(&s,"today_deposit"), get(p,"deposit")]))).unwrap_or(Value::Null);
            let wd_delta = prev.as_ref().map(|p| ui_call("pctDelta", json!([get(&s,"today_withdraw"), get(p,"withdraw")]))).unwrap_or(Value::Null);
            let spark7 = |key: &str| -> Value { json!(tr.iter().rev().take(7).rev().map(|d| { let n=js_num(d.get(key)); if n.is_nan()||n==0.0 {0.0} else {n} }).collect::<Vec<_>>()) };
            let providers_down = get(l,"providerStates").as_array().map(|a| a.iter().filter(|p| get(p,"level").as_str()==Some("down")).count()).unwrap_or(0);
            let actions_all: Vec<(Value,&str,&str,&str,&str,&str)> = vec![
                (get(&s,"pending_deposits").clone(),"adash_ac_deposits","/payment/admin/payments?tab=deposit","warning","fa-arrow-down","payments_view"),
                (get(&s,"pending_withdrawals").clone(),"adash_ac_withdrawals","/payment/admin/payments?tab=withdraw","warning","fa-arrow-up","payments_view"),
                (get(&s,"pending_support").clone(),"adash_ac_tickets","/admin/support","info","fa-life-ring","support_view"),
                (json!(providers_down),"adash_ac_providers","/admin/games/providers","danger","fa-plug-circle-xmark","games_manage"),
                (get(&s,"fraud_alerts").clone(),"adash_ac_fraud","/admin/fraud-monitoring","danger","fa-triangle-exclamation","bot_monitoring_manage"),
            ];
            let actions: Vec<_> = actions_all.into_iter().filter(|a| can(l,a.5) && js_num(Some(&a.0)) > 0.0).collect();
            let mut recent: Vec<Value> = Vec::new();
            for (key,dir) in [("recentDeposits","in"),("recentWithdrawals","out")] {
                if let Some(a) = get(l,key).as_array() { for r in a { recent.push(merged(&json!({"_dir":dir}), r.clone())); } }
            }
            recent.sort_by(|a,c| date_ms(c.get("created_at")).cmp(&date_ms(a.get("created_at"))));
            recent.truncate(8);
            let fa = if truthy(get(l,"fraudAlerts")) { get(l,"fraudAlerts").clone() } else { json!({"high":0,"medium":0,"low":0}) };
            let da = if truthy(get(l,"dupAlerts")) { get(l,"dupAlerts").clone() } else { json!({"high":0,"medium":0,"low":0}) };
            let sys = if truthy(get(l,"systemStatus")) { get(l,"systemStatus").clone() } else { json!({"components":[]}) };
            let level_text = |lv: &Value| -> String { match lv.as_str() { Some("ok")=>t("ash_status_ok"), Some("warn")=>t("ash_status_warn"), Some("down")=>t("ash_status_down"), Some("unknown")=>t("ash_status_unknown"), _=>text(lv) } };

            out += &admin_layout(root, l, lang, stamp, json!({"part":"open","title":t("anav_dashboard"),"active":"dashboard","navHeader":false}));
            out += "\n\n<section class=\"adash-hello\" aria-labelledby=\"adash-greet\">\n  <div>\n    <h1 class=\"ui-page-head__title\" id=\"adash-greet\">";
            out += &(esc(&json!(js_replace(&t(greet_key),"{name}",&name))));
            out += "</h1>\n    <p class=\"ui-page-head__sub\">";
            out += &(esc(&json!(today_str.clone())));
            out += "</p>\n  </div>\n  <form class=\"adash-range\" method=\"GET\" action=\"/admin\" role=\"search\" aria-label=\"";
            out += &(te("adash_range_label"));
            out += "\">\n    <div class=\"ui-table-toolbar__chips\" role=\"group\" aria-label=\"";
            out += &(te("adash_range_label"));
            out += "\">\n      ";
            for r in &ranges {
            out += "<a class=\"ui-chip";
            out += &(esc(&json!(if r.2 {" is-active"} else {""})));
            out += "\" href=\"";
            out += &(esc(&json!(r.1.clone())));
            out += "\"";
            if r.2 {
            out += " aria-current=\"true\"";
            }
            out += ">";
            out += &(esc(&json!(r.0.clone())));
            out += "</a>";
            }
            out += "\n      <button type=\"button\" class=\"ui-chip";
            out += &(esc(&json!(if custom_range {" is-active"} else {""})));
            out += "\" data-adash-custom aria-expanded=\"";
            out += &(esc(&json!(if custom_range {"true"} else {"false"})));
            out += "\" aria-controls=\"adash-custom\">";
            out += &(te("adash_range_custom"));
            out += "</button>\n    </div>\n    <div class=\"adash-range__custom";
            out += &(esc(&json!(if custom_range {""} else {" u-hidden"})));
            out += "\" id=\"adash-custom\">\n      <label class=\"sr-only\" for=\"adash-from\">";
            out += &(te("aui_date_from"));
            out += "</label>\n      <input class=\"ui-input\" type=\"date\" id=\"adash-from\" name=\"from\" value=\"";
            out += &(esc(get(&dr,"from")));
            out += "\">\n      <label class=\"sr-only\" for=\"adash-to\">";
            out += &(te("aui_date_to"));
            out += "</label>\n      <input class=\"ui-input\" type=\"date\" id=\"adash-to\" name=\"to\" value=\"";
            out += &(esc(get(&dr,"to")));
            out += "\">\n      <button class=\"ui-btn ui-btn--secondary ui-btn--sm\" type=\"submit\">";
            out += &(te("aui_apply_filter"));
            out += "</button>\n    </div>\n  </form>\n</section>\n\n";
            out += "\n<section class=\"adash-actions\" aria-label=\"";
            out += &(te("adash_action_center"));
            out += "\">\n  ";
            if !actions.is_empty() {
            out += "  <h2 class=\"sr-only\">";
            out += &(te("adash_action_center"));
            out += "</h2>\n  <div class=\"adash-actions__row\">\n    ";
            for a in &actions {
            out += "    <a class=\"ui-chip ui-chip--";
            out += &(esc(&json!(a.3)));
            out += " adash-action\" href=\"";
            out += &(esc(&json!(a.2)));
            out += "\"><i class=\"fas ";
            out += &(esc(&json!(a.4)));
            out += "\" aria-hidden=\"true\"></i><span>";
            out += &(esc(&json!(js_replace(&t(a.1),"{n}",&fmt_num(&a.0,0)))));
            out += "</span><i class=\"fas fa-arrow-right adash-action__go\" aria-hidden=\"true\"></i></a>\n    ";
            }
            out += "  </div>\n  ";
            } else {
            out += "  <p class=\"adash-done\"><i class=\"fas fa-circle-check\" aria-hidden=\"true\"></i><span>";
            out += &(te("adash_all_done"));
            out += "</span></p>\n  ";
            }
            out += "</section>\n\n";
            out += "\n<section class=\"u-grid u-grid--kpi adash-kpis\" aria-label=\"";
            out += &(te("adash_kpis"));
            out += "\">\n  ";
            out += &(inc(root,l,lang,stamp,"kpi-card",json!({"kpiLabel":t("adash_kpi_profit"),"kpiValue":get(&s,"today_profit"),"kpiFormat":"money","kpiHero":true,
                "kpiDelta":ui_call("pctDelta",json!([get(&s,"today_profit"),get(&s,"yesterday_profit")])),"kpiDeltaInvert":false,
                "kpiSub":js_replace(&t("adash_kpi_profit_sub"),"{v}",&fmt_money(get(&s,"yesterday_profit"))),
                "kpiIcon":"fa-chart-line","kpiIconTone":null,"kpiSpark":null,"kpiHref":if can(l,"reports_view") {json!("/admin/reports")} else {Value::Null}})));
            out += "\n  ";
            out += &(inc(root,l,lang,stamp,"kpi-card",json!({"kpiLabel":t("adash_kpi_deposit"),"kpiValue":get(&s,"today_deposit"),"kpiFormat":"money","kpiHero":false,
                "kpiDelta":dep_delta.clone(),"kpiDeltaInvert":false,
                "kpiSub":format!("{} · {}", js_replace(&t("adash_kpi_count"),"{n}",&fmt_num(get(&s,"today_deposit_count"),0)), js_replace(&t("adash_kpi_lifetime"),"{v}",&fmt_money(get(&s,"total_deposits_all_time")))),
                "kpiIcon":"fa-arrow-down","kpiIconTone":"success","kpiSpark":spark7("deposit"),"kpiHref":if can(l,"reports_view") {json!("/payment/admin/summary")} else {Value::Null}})));
            out += "\n  ";
            out += &(inc(root,l,lang,stamp,"kpi-card",json!({"kpiLabel":t("adash_kpi_withdraw"),"kpiValue":get(&s,"today_withdraw"),"kpiFormat":"money","kpiHero":false,
                "kpiDelta":wd_delta.clone(),"kpiDeltaInvert":true,
                "kpiSub":format!("{} · {}", js_replace(&t("adash_kpi_count"),"{n}",&fmt_num(get(&s,"today_withdraw_count"),0)), js_replace(&t("adash_kpi_lifetime"),"{v}",&fmt_money(get(&s,"total_withdrawals_all_time")))),
                "kpiIcon":"fa-arrow-up","kpiIconTone":"danger","kpiSpark":spark7("withdraw"),"kpiHref":if can(l,"reports_view") {json!("/payment/admin/summary")} else {Value::Null}})));
            out += "\n  ";
            out += &(inc(root,l,lang,stamp,"kpi-card",json!({"kpiLabel":t("adash_kpi_active"),"kpiValue":get(&s,"active_users"),"kpiFormat":"int","kpiHero":false,
                "kpiDelta":null,"kpiDeltaInvert":false,
                "kpiSub":js_replace(&t("adash_kpi_active_sub"),"{n}",&fmt_num(get(&s,"new_users_today"),0)),
                "kpiIcon":"fa-user-check","kpiIconTone":"info","kpiSpark":null,"kpiHref":if can(l,"users_view") {json!("/admin/users")} else {Value::Null}})));
            out += "\n</section>\n\n";
            out += "\n<script type=\"application/json\" id=\"adash-chart-data\">";
            out += &(json_safe(json!({
                "days": tr.iter().map(|d| ui_str("isoDay", json!([get(d,"day")]))).collect::<Vec<_>>(),
                "deposit": tr.iter().map(|d| js_num_value({ let n=js_num(d.get("deposit")); if n.is_nan()||n==0.0 {0.0} else {n} })).collect::<Vec<_>>(),
                "withdraw": tr.iter().map(|d| js_num_value({ let n=js_num(d.get("withdraw")); if n.is_nan()||n==0.0 {0.0} else {n} })).collect::<Vec<_>>(),
                "users": get(l,"userGrowth").as_array().map(|a| a.iter().map(|d| js_num_value({ let n=js_num(d.get("count")); if n.is_nan()||n==0.0 {0.0} else {n} })).collect::<Vec<_>>()).unwrap_or_default(),
                "labels": {"deposit":t("adash_chart_deposit"),"withdraw":t("adash_chart_withdraw"),"net":t("adash_chart_net"),"users":t("adash_chart_users")},
                "lang": lang })));
            out += "</script>\n<section class=\"u-grid u-grid--main-side adash-charts\">\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\">\n      <div><h2 class=\"ui-card__title\"><i class=\"fas fa-chart-area\" aria-hidden=\"true\"></i><span>";
            out += &(esc(&json!(js_replace(&t("adash_chart_title"),"{n}",&tr.len().to_string()))));
            out += "</span></h2>\n      <p class=\"ui-card__sub\">";
            out += &(te("adash_chart_sub"));
            out += "</p></div>\n    </div>\n    <div class=\"ui-card__body\">\n      <div class=\"adash-chart adash-chart--lg\"><canvas id=\"adash-revenue\" role=\"img\" aria-label=\"";
            out += &(esc(&json!(js_replace(&t("adash_chart_title"),"{n}",&tr.len().to_string()))));
            out += "\"></canvas></div>\n      ";
            out += "\n      <dl class=\"adash-chart-sum\">\n        <div><dt>";
            out += &(te("adash_chart_deposit"));
            out += "</dt><dd>";
            out += &(money_html(&json!(tr.iter().map(|d| { let n=js_num(d.get("deposit")); if n.is_nan() {0.0} else {n} }).sum::<f64>()), Some("in")));
            out += "</dd></div>\n        <div><dt>";
            out += &(te("adash_chart_withdraw"));
            out += "</dt><dd>";
            out += &(money_html(&json!(tr.iter().map(|d| { let n=js_num(d.get("withdraw")); if n.is_nan() {0.0} else {n} }).sum::<f64>()), Some("out")));
            out += "</dd></div>\n        <div><dt>";
            out += &(te("adash_chart_net"));
            out += "</dt><dd>";
            out += &(money_html(&json!(tr.iter().map(|d| { let a=js_num(d.get("deposit")); let c=js_num(d.get("withdraw")); (if a.is_nan() {0.0} else {a})-(if c.is_nan() {0.0} else {c}) }).sum::<f64>()), Some("auto")));
            out += "</dd></div>\n      </dl>\n    </div>\n  </div>\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\">\n      <div><h2 class=\"ui-card__title\"><i class=\"fas fa-user-plus\" aria-hidden=\"true\"></i><span>";
            out += &(te("adash_chart_users"));
            out += "</span></h2>\n      <p class=\"ui-card__sub\">";
            out += &(esc(&json!(js_replace(&t("adash_users_sub"),"{n}",&fmt_num(&json!(get(l,"userGrowth").as_array().map(|a| a.iter().map(|d| { let n=js_num(d.get("count")); if n.is_nan() {0.0} else {n} }).sum::<f64>()).unwrap_or(0.0)),0)))));
            out += "</p></div>\n    </div>\n    <div class=\"ui-card__body\"><div class=\"adash-chart\"><canvas id=\"adash-users\" role=\"img\" aria-label=\"";
            out += &(te("adash_chart_users"));
            out += "\"></canvas></div></div>\n  </div>\n</section>\n\n";
            out += "\n<section class=\"u-grid u-grid--main-side\">\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\">\n      <div><h2 class=\"ui-card__title\"><i class=\"fas fa-bolt\" aria-hidden=\"true\"></i><span>";
            out += &(te("adash_recent_title"));
            out += "</span><span class=\"ui-badge ui-badge--sm ui-badge--brand\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>";
            out += &(te("adash_live"));
            out += "</span></span></h2></div>\n      ";
            if can(l,"payments_view") {
            out += "<a class=\"ui-btn ui-btn--ghost ui-btn--sm\" href=\"/payment/admin/payments\"><span>";
            out += &(te("adash_view_all"));
            out += "</span><i class=\"fas fa-arrow-right\" aria-hidden=\"true\"></i></a>";
            }
            out += "\n    </div>\n    <div class=\"ui-card__body\">\n      <ul class=\"ui-list\" id=\"adash-recent\" data-can-payments=\"";
            out += &(esc(&json!(if can(l,"payments_view") {"1"} else {"0"})));
            out += "\" aria-live=\"polite\">\n        ";
            if recent.is_empty() {
            out += "        <li>";
            out += &(inc(root,l,lang,stamp,"empty-state",json!({"emptyIcon":"fa-receipt","emptyTitle":t("adash_recent_empty"),"emptyText":false,"emptyTone":null})));
            out += "</li>\n        ";
            }
            out += "        ";
            for r in &recent {
            out += "        <li class=\"ui-list__item\" data-pr-id=\"";
            out += &(esc(get(r,"id")));
            out += "\">\n          <span class=\"ui-avatar\" aria-hidden=\"true\">";
            out += &(esc(&json!(initials(get(r,"username")))));
            out += "</span>\n          <div class=\"ui-list__main\">\n            <div class=\"ui-list__title\">";
            out += &(esc(get(r,"username")));
            out += "</div>\n            <div class=\"ui-list__meta\">";
            out += &(esc(&json!(t(if get(r,"_dir").as_str()==Some("in") {"adash_type_deposit"} else {"adash_type_withdraw"}))));
            if truthy(get(r,"method")) {
            out += " · ";
            out += &(esc(&json!(text(get(r,"method")).to_uppercase())));
            }
            out += " · <time datetime=\"";
            out += &(esc(&json!(iso_time(get(r,"created_at")))));
            out += "\" data-reltime>";
            out += &(esc(&json!(rel_time(get(r,"created_at"), t))));
            out += "</time></div>\n          </div>\n          <div class=\"u-right\">\n            <div>";
            out += &(money_html(get(r,"amount"), get(r,"_dir").as_str()));
            out += "</div>\n            ";
            out += &(inc(root,l,lang,stamp,"badge",json!({"badgeStatus":get(r,"status"),"badgeLabel":null,"badgeTone":null,"badgeSize":"sm","badgeIcon":null})));
            out += "\n          </div>\n        </li>\n        ";
            }
            out += "      </ul>\n    </div>\n  </div>\n\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\">\n      <div><h2 class=\"ui-card__title\"><i class=\"fas fa-shield-halved\" aria-hidden=\"true\"></i><span>";
            out += &(te("adash_risk_title"));
            out += "</span></h2>\n      <p class=\"ui-card__sub\">";
            out += &(te("adash_risk_sub"));
            out += "</p></div>\n    </div>\n    <div class=\"ui-card__body\">\n      ";
            for g in [("adash_risk_fraud",&fa,"/admin/fraud-monitoring"),("adash_risk_dup",&da,"/admin/duplicate-accounts")] {
            out += "      <div class=\"adash-risk\">\n        <div class=\"u-row u-row--between\"><span class=\"u-strong\">";
            out += &(esc(&json!(t(g.0))));
            out += "</span>";
            if can(l,"bot_monitoring_manage") {
            out += "<a class=\"u-small\" href=\"";
            out += &(esc(&json!(g.2)));
            out += "\">";
            out += &(te("adash_view"));
            out += "</a>";
            }
            out += "</div>\n        <div class=\"adash-risk__levels\">\n          <span class=\"ui-badge ui-badge--danger\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>";
            out += &(te("adash_risk_high"));
            out += " · <span class=\"u-num\">";
            out += &(esc(&json!(or(get(g.1,"high"),"0"))));
            out += "</span></span></span>\n          <span class=\"ui-badge ui-badge--warning\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>";
            out += &(te("adash_risk_medium"));
            out += " · <span class=\"u-num\">";
            out += &(esc(&json!(or(get(g.1,"medium"),"0"))));
            out += "</span></span></span>\n          <span class=\"ui-badge ui-badge--info\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>";
            out += &(te("adash_risk_low"));
            out += " · <span class=\"u-num\">";
            out += &(esc(&json!(or(get(g.1,"low"),"0"))));
            out += "</span></span></span>\n        </div>\n      </div>\n      ";
            }
            out += "    </div>\n  </div>\n</section>\n\n";
            out += "\n<section class=\"ui-card adash-system\" aria-labelledby=\"adash-sys-title\">\n  <div class=\"ui-card__head\">\n    <div><h2 class=\"ui-card__title\" id=\"adash-sys-title\"><i class=\"fas fa-server\" aria-hidden=\"true\"></i><span>";
            out += &(te("adash_system_title"));
            out += "</span></h2></div>\n    ";
            if can(l,"system_diagnostics_view") {
            out += "<a class=\"ui-btn ui-btn--ghost ui-btn--sm\" href=\"/admin/system-diagnostics\"><span>";
            out += &(te("adash_view"));
            out += "</span><i class=\"fas fa-arrow-right\" aria-hidden=\"true\"></i></a>";
            }
            out += "\n  </div>\n  <div class=\"ui-card__body\">\n    <ul class=\"adash-system__row\">\n      ";
            for c in &get(&sys,"components").as_array().cloned().unwrap_or_default().into_iter().filter(|c| get(c,"key").as_str()!=Some("providers")).collect::<Vec<_>>() {
            out += "      <li";
            if get(c,"key").as_str()==Some("backup") {
            out += " class=\"backup-health\" data-level=\"";
            out += &(esc(get(c,"level")));
            out += "\"";
            }
            out += ">";
            out += &(inc(root,l,lang,stamp,"status-dot",json!({"dotState":get(c,"level"),"dotLabel":t(&format!("ash_comp_{}",text(get(c,"key"))))})));
            out += "<span class=\"u-small u-text-2\">";
            out += &(esc(&json!(level_text(get(c,"level")))));
            out += "</span>\n        ";
            if get(c,"key").as_str()==Some("backup") {
            out += "        ";
            if truthy(get(c,"at")) {
            out += "<span class=\"u-small u-text-2\">";
            out += &(te("adash_backup_last"));
            out += " <time class=\"bh-last-success\" datetime=\"";
            out += &(esc(&json!(iso_time(get(c,"at")))));
            out += "\" data-reltime>";
            out += &(esc(&json!(rel_time(get(c,"at"), t))));
            out += "</time></span>";
            } else {
            out += "<span class=\"u-small u-danger\">";
            out += &(te("adash_backup_none"));
            out += "</span>";
            }
            out += "\n        ";
            if can(l,"backups_manage") {
            out += "<a class=\"u-small\" href=\"/admin/backups\">";
            out += &(te("adash_view"));
            out += "</a>";
            }
            out += "\n        ";
            }
            out += "</li>\n      ";
            }
            out += "      ";
            for p in &get(l,"providerStates").as_array().cloned().unwrap_or_default() {
            out += "      <li>";
            out += &(inc(root,l,lang,stamp,"status-dot",json!({"dotState":get(p,"level"),"dotLabel":get(p,"name")})));
            out += "<span class=\"u-small u-text-2\">";
            out += &(esc(&json!(t(&format!("adash_provider_{}",text(get(p,"state")))))));
            out += "</span></li>\n      ";
            }
            out += "    </ul>\n  </div>\n</section>\n\n<script src=\"/js/vendor/chart.umd.min.js\"></script>\n<script src=\"/js/views/admin-dashboard.js\"></script>\n";
            out += &admin_layout(root, l, lang, stamp, json!({"part":"close","__resolved":get(l,"__resolvedClose")}));
            out += "\n";
        }
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }
    #[test]
    fn parity_batch_night6() {
        let out = r("admin-contest-payouts", json!({"saved":true,"saveError":"<x>","monthsBack":2,"monthName":"Dec",
            "payouts":[{"rank":1,"username":"u<x>","referrals_count":9,"prize_label":"৳500","status":"pending","id":7},
                       {"rank":2,"username":"v","referrals_count":3,"prize_label":"৳200","status":"paid","paid_at":"2026-12-30T10:00:00.000Z","paid_by_username":"boss","notes":"n<x>"}],
            "history":[{"contest_month":"2026-11","rank":1,"username":"w","prize_label":"৳500","paid_at":"2026-12-01T10:00:00.000Z","paid_by_username":"boss"}]}));
        assert!(out.contains("data-markpaid-id=\"7\"") && out.contains("data-markpaid-name=\"u&lt;x&gt;\""), "{out}");
        assert!(out.contains("&lt;x&gt;") && out.contains("ui-badge--warning") && out.contains("ui-badge--success"), "{out}");
        assert!(out.contains("<option value=\"2\" selected>"), "{out}");
        assert!(out.contains("@w") && out.contains("admin_empty_month_winners") == false, "{out}");

        let out = r("admin-dashboard", json!({"user":{"full_name":"Boss <x>","username":"boss"},
            "stats":{"today_profit":1000,"yesterday_profit":500,"today_deposit":2000,"today_deposit_count":4,"total_deposits_all_time":9000,
                     "today_withdraw":700,"today_withdraw_count":2,"total_withdrawals_all_time":3000,"active_users":42,"new_users_today":3,
                     "pending_deposits":2,"pending_withdrawals":0,"pending_support":1,"fraud_alerts":0},
            "dateRange":{"from":"2026-12-24","to":"2026-12-30"},
            "revenueTrend":[{"day":"2026-12-29","deposit":100,"withdraw":40},{"day":"2026-12-30","deposit":200,"withdraw":50}],
            "userGrowth":[{"day":"2026-12-30","count":3}],
            "recentDeposits":[{"id":1,"username":"u<x>","method":"bkash","amount":500,"status":"approved","created_at":"2026-12-30T10:00:00.000Z"}],
            "recentWithdrawals":[{"id":2,"username":"v","method":"nagad","amount":300,"status":"pending","created_at":"2026-12-30T11:00:00.000Z"}],
            "fraudAlerts":{"high":1,"medium":2,"low":3},"dupAlerts":{"high":0,"medium":1,"low":0},
            "systemStatus":{"components":[{"key":"database","level":"ok"},{"key":"backup","level":"warn","at":"2026-12-30T09:00:00.000Z"},{"key":"providers","level":"down"}]},
            "providerStates":[{"level":"down","name":"Prov <x>","state":"down"}]}));
        assert!(out.contains("adash-ac") || out.contains("adash-action"), "{out}");
        assert!(out.contains("u&lt;x&gt;") && out.contains("BKASH"), "{out}");
        assert!(out.contains("\"deposit\":[100,200]") && out.contains("adash-chart-data"), "{out}");
        assert!(out.contains("Prov &lt;x&gt;") && out.contains("backup-health"), "{out}");
        assert!(out.contains("/admin?from=2026-12-24&amp;to=2026-12-30") || out.contains("/admin?from=2026-12-24&to=2026-12-30"), "{out}");

        let out = r("admin-diagnostics", json!({"report":{"overall":"warning","timestamp":"2026-12-30T10:00:00.000Z","checks":{
            "postgres":{"status":"healthy","latencyMs":12,"userCount":99},
            "redis":{"status":"error","error":"down <x>"},
            "memory":{"status":"warning","usagePct":80,"freeMB":100,"totalMB":512},
            "uptime":{"status":"healthy","appUptime":"2d","nodeVersion":"v20","cpus":2,"pid":123}}}}));
        assert!(out.contains("PostgreSQL") && out.contains("12 ms") && out.contains("down <x>"), "{out}");
        assert!(out.contains("value=\"80\"") && out.contains("Warning") && out.contains("GET /health"), "{out}");

        let out = r("admin-localization", json!({"total":120,"missingCount":1,"q":"a<x>","rows":[
            {"key":"k1","bn":"বাংলা","en":"English","missingBn":false,"missingEn":false},
            {"key":"k2","bn":"","en":"Only EN","missingBn":true,"missingEn":false}]}));
        assert!(out.contains("value=\"a&lt;x&gt;\"") && out.contains("stat-pill--danger"), "{out}");
        assert!(out.contains("key-code\">k2") && out.contains("badge-missing") && out.contains("বাংলা"), "{out}");

        let out = r("admin-markets", json!({"match":{"id":5,"team_a":"A <x>","team_b":"B","sport":"Cricket"},
            "markets":[{"id":9,"name":"Winner <x>","type":"match_winner","status":"open",
                        "runners":[{"key":"1","label":"A","odd":1.85},{"key":"2","label":"B","odd":null}],"odds":{"1":1.85,"2":2.1}},
                       {"id":10,"name":"Settled M","type":"bookmaker","status":"settled","runners":[]}]}));
        assert!(out.contains("Winner &lt;x&gt;") && out.contains("/admin/markets/9/odds"), "{out}");
        assert!(out.contains("name=\"odd_1\" value=\"1.85\"") && out.contains("data-settle-runners=\"1,2\""), "{out}");
        assert!(out.contains("/admin/markets/5/cricket-template"), "{out}");

        let out = r("admin-security-status", json!({"canManage":true,"s":{
            "missing":[],"production":true,"sessionSecretOk":true,"proxy":{"ip":"1.2.3.4","hops":2,"chain":"a > b"},
            "mediaStore":false,"env":[{"name":"DATABASE_URL","required":true,"ok":true},{"name":"OPT_X","required":false,"ok":false}],
            "keys":[{"name":"K1","set":true}],
            "stored":{"total":10,"onSession":1,"other":2,"unreadable":0,"ready":true},
            "identity":[{"field":"phone","users":[{"id":3,"username":"u<x>"}]}],
            "callbacks":[{"path":"/cb/bkash","enabled":true},{"path":"/cb/nagad","enabled":false,"reason":"disabled"}],
            "policy":{"holdHours":24,"commissionOn":true},
            "admins":{"total":2,"legacy":1,"without_2fa":0},
            "backup":{"at":"2026-12-30T10:00:00.000Z","encrypted":true,"keySet":true}}}));
        assert!(out.contains("data-launch=\"yes\"") && out.contains("data-sec=\"env-DATABASE_URL\""), "{out}");
        assert!(out.contains("u&lt;x&gt; (#3)") && out.contains("data-sec=\"cb-bkash\""), "{out}");
        assert!(out.contains("/admin/security-status/re-encrypt"), "{out}");
        let out = r("admin-security-status", json!({"loadError":true,"s":null}));
        assert!(out.contains("admin_diagnostic_failed_log"), "{out}");

        let out = r("admin-tickets", json!({"csrfToken":"tok<x>","success":["ok <x>"],"error":[],
            "events":[{"id":4,"title":"Final <x>","status":"on_sale","competition":"Cup","venue":"Stadium",
                       "event_date":"2026-12-30T10:00:00.000Z","sold_qty":50,"total_qty":100}],
            "orders":[{"id":8,"order_ref":"R1","username":"u<x>","title":"Final","qty":2,"total":1000,
                       "status":"paid","created_at":"2026-12-30T10:00:00.000Z"}]}));
        assert!(out.contains("Final &lt;x&gt;") && out.contains("ok &lt;x&gt;"), "{out}");
        assert!(out.contains("<strong>50</strong> / 100") && out.contains("৳ 1,000"), "{out}");
        assert!(out.contains("/admin/tickets/orders/8/refund") && out.contains("value=\"tok&lt;x&gt;\""), "{out}");

        let out = r("leaderboard", json!({"cspNonce":"n","users":[
            {"username":"mahmud","wins":5,"total_bets":9,"total_points":120},
            {"username":"u<x>","avatar":"/a.png","wins":1,"total_bets":2,"total_points":10}]}));
        assert!(out.contains("rank rank-1\">1") && out.contains(">M</div>"), "{out}");
        assert!(out.contains("u&lt;x&gt;") && out.contains("120"), "{out}");
        assert!(r("leaderboard", json!({"cspNonce":"n","users":[]})).contains("No data found"));

        let out = r("payment-deposit", json!({"cspNonce":"n","minDeposit":100,"feePct":0,"bonusPct":50,
            "accounts":[{"id":1,"method":"nagad","accountType":"agent","accountNumber":"01<x>"}]}));
        assert!(out.contains("data-amt=\"200\"") && out.contains("amount-btn selected"), "{out}");
        assert!(out.contains("01\\u003cx>") && out.contains("value=\"200\""), "{out}");
        assert!(out.contains("id=\"depositForm\"") && out.contains("want_bonus_choice"), "{out}");

        let out = r("profile-chat", json!({"cspNonce":"n","user":{"id":7},"supportCategories":{
            "deposit":{"icon":"💰","labelKey":"chat_cat_deposit","form":true,"required":["transactionId"]},
            "other":{"icon":"❓","labelKey":"chat_cat_other"}}}));
        assert!(out.contains("data-category=\"deposit\"") && out.contains("sc-option-wide"), "{out}");
        assert!(out.contains("\"userId\":7") && out.contains("chat_cat_deposit"), "{out}");

        let out = r("profile-login-history", json!({"cspNonce":"n","page":2,"hasMore":true,"logins":[
            {"deviceType":"Mobile","browser":"<Chrome>","os":"Android","ip":"1.2.3.4","location":"Dhaka",
             "created_at":"2026-12-30T02:40:56.000Z","is_new_device":true}]}));
        assert!(out.contains("fa-mobile-screen") && out.contains("&lt;Chrome&gt; · Android"), "{out}");
        assert!(out.contains("/profile/login-history?page=1") && out.contains("/profile/login-history?page=3"), "{out}");

        let out = r("profile-loyalty", json!({"cspNonce":"n","lang":"en",
            "loyalty":{"points":1500,"coinValue":150,"minRedeem":100,
                       "history":[{"reason":"earn","created_at":"2026-12-30T10:00:00.000Z","points":50},
                                  {"reason":"redeem","created_at":"2026-12-29T10:00:00.000Z","points":-20}]},
            "vip":{"current":{"name":"Gold"},"level":3,"progress":40,"next":{"name":"Plat"},"toNext":500}}));
        assert!(out.contains("1,500") && out.contains("VIP Gold"), "{out}");
        assert!(out.contains("width:40%") && out.contains("+</") == false && out.contains("+50"), "{out}");
        assert!(out.contains("#ef4444") && out.contains("-20"), "{out}");

        let out = r("profile-missions", json!({"cspNonce":"n","lang":"en","user":{"username":"mahmud","coins":1234.5},
            "missions":{"daily":[
                {"id":1,"title":"Play 5 games","targetType":"games","period":"daily","progress":5,"target":5,"reward":50,"pct":100,"done":true,"claimed":false},
                {"id":2,"title":"Deposit","targetType":"deposit","period":"daily","progress":10,"target":100,"reward":20,"pct":10,"done":false,"claimed":true}],
                        "weekly":[],"special":[]}}));
        assert!(out.contains("Play 5 games") && out.contains("/profile/missions/claim/1"), "{out}");
        assert!(out.contains("1,234.50") && out.contains("data-panel=\"done\""), "{out}");
        assert!(out.contains("100%") && out.contains("msn_none"), "{out}");

        let out = r("tournament-detail", json!({"cspNonce":"n","user":{"id":1},"joined":false,
            "tournament":{"id":6,"name":"Cup <x>","status":"live","prize_pool":10000,"entry_fee":0,
                          "description":"Desc","sport":"cricket","start_date":"2026-12-30T10:00:00.000Z",
                          "end_date":"2027-01-05T10:00:00.000Z","max_participants":64},
            "participants":[{"username":"mahmud","points":90},{"username":"u<x>","points":80}]}));
        assert!(out.contains("Cup &lt;x&gt;") && out.contains("status-live"), "{out}");
        assert!(out.contains(">Free<") && out.contains("12/30/2026"), "{out}");
        assert!(out.contains("\"tournamentId\":6") && out.contains("u&lt;x&gt;"), "{out}");

        for p in ["admin/contest-payouts", "admin/dashboard", "admin/diagnostics", "admin/localization",
                  "admin/markets", "admin/security-status", "admin/tickets", "leaderboard",
                  "payment/deposit", "profile/chat", "profile/login-history", "profile/loyalty",
                  "profile/missions", "tournament-detail", "partials/floating-promo"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}

}

pub(crate) mod night7 {
//! night-batch-7 admin পেজ — native Rust rendering (partials.rs থেকে আলাদা ফাইল)।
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

/// adminUi.* (page.js) — হিসাব admin_ui.rs-এ
fn ui_call(op: &str, args: Value) -> Value { crate::admin_ui::call(&json!({"op": op, "args": args})) }

fn ui_str(op: &str, args: Value) -> String { text(&ui_call(op, args)) }

fn status_badge(s: &Value, label: &str) -> String { ui_str("statusBadge", json!([s, label])) }

/// en-US তারিখ: "Nov 14, 2023, 10:13 PM" (second থাকলে সেকেন্ডসহ)
fn us_date(v: Option<&Value>, second: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    const MON: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{} {d}, {y}, {h12}:{min:02}{} {}", MON[(m - 1) as usize],
        if second { format!(":{sec:02}") } else { String::new() }, if h < 12 { "AM" } else { "PM" })
}
/// bn-BD/en-GB তারিখ (user-detail joined): en-GB "14 Nov 2023", bn-BD বাংলা অঙ্কে "১৪ নভে, ২০২৩"

/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    super::super::render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

/// intl.js Number#toLocaleString('en-US'|'bn-BD') (ভগ্নাংশ সর্বোচ্চ ৩ ঘর)
fn locale_num(v: Option<&Value>, en: bool) -> String {
    // numeric কলাম JSON-এ লেখা হয়ে আসে, আর JS-এ লেখার toLocaleString() লেখাটাই ফেরত দেয়
    if let Some(Value::String(s)) = v { return s.clone(); }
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

fn encode_uri(s: &str) -> String { s.bytes().map(|b| match b { b'A'..=b'Z'|b'a'..=b'z'|b'0'..=b'9'|b'-'|b'_'|b'.'|b'~'|b'!'|b'*'|b'\''|b'('|b')' => (b as char).to_string(), _ => format!("%{b:02X}") }).collect() }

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

/// intl.js en-IN ২ ঘর দশমিক (Number(n || 0).toLocaleString('en-IN', {min:2,max:2}))
fn money2(v: &Value) -> String {
    let n = if truthy(v) { js_num(Some(v)) } else { 0.0 };
    if n.is_nan() { return "NaN".into(); }
    if !n.is_finite() { return format!("{}∞", if n < 0.0 { "-" } else { "" }); }
    let s = format!("{:.2}", n.abs());
    let (whole, frac) = s.split_once('.').unwrap_or((&s, "00"));
    format!("{}{}.{frac}", if n < 0.0 { "-" } else { "" }, group_num(whole, false))
}
/// সংখ্যার পূর্ণ অংশে কমা: en হলে হাজার, নইলে লাখ (en-IN/bn-BD)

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

/// intl.js new Date(v).toLocaleString('en-GB') (UTC)
fn gb_datetime(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}")
}
/// sms-health hWhen: en-GB, Asia/Dhaka, দিন-মাস-ঘণ্টা-মিনিট
/// en-GB তারিখ (দিন/মাস/বছর, দুই অঙ্ক)

/// sms-health hWhen: en-GB, Asia/Dhaka, দিন-মাস-ঘণ্টা-মিনিট
/// en-GB তারিখ (দিন/মাস/বছর, দুই অঙ্ক)
fn gb_day(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, ..) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}")
}
/// JS লেখার দৈর্ঘ্য (UTF-16 একক)

/// JS slice(0, 120)
/// JS slice(0, n) UTF-16 এককে
fn slice_utf16(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}
/// intl.js toLocaleString('en-US', { timeZone: 'Asia/Dhaka' })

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

/// JS String(v); ঘর না থাকলে "undefined", null হলে "null"
fn string_of(v: Option<&Value>) -> String {
    match v { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(x) => text(x) }
}
/// Math.max(lo, Math.min(hi, n)) — NaN হলে NaN-ই থাকে

/// মূল locals-এর ওপর include-এর মান বসিয়ে
fn merged(l: &Value, extra: Value) -> Value {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    inner
}
/// admin-layout include

/// admin-layout include
fn admin_layout(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    super::super::render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}
/// legacy-admins-এর নিজের esc(): " → &quot;, একক উদ্ধৃতি ছোঁয় না
/// escapeHtml (news-detail/role-edit): " → &quot;, ' → &#39;, null হলে খালি

/// legacy-admins-এর নিজের esc(): " → &quot;, একক উদ্ধৃতি ছোঁয় না
/// escapeHtml (news-detail/role-edit): " → &quot;, ' → &#39;, null হলে খালি
fn esc_html_q(v: &Value) -> String {
    if v.is_null() { return String::new(); }
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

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
        "admin-agents" => {
            let big_t = { let v = get(get(&l, "overview"), "totals"); if truthy(v) { v.clone() } else { json!({}) } };
            let split_v = get(get(&l, "overview"), "split").clone();
            let v = or(get(&l, "view"), "agents");
            let summary_href = format!("/admin/agents?from={}&to={}&view=summary",
                encode_uri(&string_of(get(&l, "range").get("from"))), encode_uri(&string_of(get(&l, "range").get("to"))));
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "agents", "part": "open", "desktop": true, "title": json!(t("agent_admin_title")), "active": "agents", "pageHeader": {"phTitle": json!(t("agent_admin_title")), "phSubtitle": json!(t("agent_admin_sub"))}})));
            out += "\n\n  ";
            out += &(inc(root, &l, lang, stamp, "agent-subnav", json!({"navActive": json!(v), "navItems": [{"v": "agents", "href": "/admin/agents", "icon": "fa-user-tie", "label": json!(t("agent_list_heading"))}, {"v": "create", "href": "/admin/agents?view=create", "icon": "fa-user-plus", "label": json!(t("agent_create_heading"))}, {"v": "history", "href": "/admin/agents?view=history", "icon": "fa-clock-rotate-left", "label": json!(t("agent_nav_history"))}, {"v": "summary", "href": json!(summary_href.clone()), "icon": "fa-chart-simple", "label": json!(t("agent_nav_summary"))}], "search": {"action": "/admin/agents", "q": get(&l, "q").clone(), "placeholder": json!(t("agent_search_placeholder"))}})));
            out += "\n\n  ";
            if truthy(get(&l, "loadError")) {
            out += &(inc(root, &l, lang, stamp, "load-error", json!({})));
            }
            out += "\n\n";
            if (v == "create") {
            out += "\n  <div class=\"ui-card ui-card--pad u-mb-4\">\n    <div class=\"ui-card__head\"><span><i class=\"fas fa-user-plus\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_create_heading"));
            out += "</span></div>\n    <form method=\"POST\" action=\"/admin/agents/create\" class=\"u-stack u-stack--sm adm-agcreate\" autocomplete=\"off\">\n      <div class=\"ui-field\">\n        <label class=\"ui-label\" for=\"agUser\">";
            out += &(te("agent_col_username"));
            out += "</label>\n        <input id=\"agUser\" class=\"ui-input\" type=\"text\" name=\"username\" required minlength=\"3\" maxlength=\"20\" pattern=\"[A-Za-z0-9_.]{3,20}\" autocapitalize=\"none\" spellcheck=\"false\" autocomplete=\"off\">\n      </div>\n      <div class=\"ui-field\">\n        <label class=\"ui-label\" for=\"agPass\">";
            out += &(te("agent_col_password"));
            out += "</label>\n        <input id=\"agPass\" class=\"ui-input\" type=\"password\" name=\"password\" required minlength=\"14\" autocomplete=\"new-password\">\n      </div>\n      <div class=\"ui-field\">\n        <label class=\"ui-label\" for=\"agPass2\">";
            out += &(te("agent_col_password_confirm"));
            out += "</label>\n        <input id=\"agPass2\" class=\"ui-input\" type=\"password\" name=\"confirmPassword\" required minlength=\"14\" autocomplete=\"new-password\">\n      </div>\n      <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-plus\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_create_btn"));
            out += "</button>\n    </form>\n  </div>\n\n";
            } else if (v == "history") {
            out += "\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\"><span><i class=\"fas fa-clock-rotate-left\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_nav_history"));
            out += "</span></div>\n    <div class=\"ui-table-scroll\">\n      <table class=\"ui-table adm-agtable\">\n        <thead><tr><th>#</th><th>";
            out += &(te("agent_col_date"));
            out += "</th><th>";
            out += &(te("agent_col_agent"));
            out += "</th>\n          <th class=\"u-num\">";
            out += &(te("agent_col_given"));
            out += "</th><th class=\"u-num\">";
            out += &(te("agent_col_taken"));
            out += "</th><th class=\"u-num\">";
            out += &(te("agent_col_balance_after"));
            out += "</th></tr></thead>\n        <tbody>\n          ";
            if (get(&l, "history").as_array().map_or(0, |a| a.len()) != 0) {
            for (i, l_v) in get(&l, "history").as_array().cloned().unwrap_or_default().iter().enumerate() { let i = i as i64; let l_v = l_v;
            out += "\n            <tr>\n              <td class=\"u-mono adm-sn\">";
            out += &(esc(&json!(num_str((i as f64 + 1.0)))));
            out += "</td>\n              <td class=\"u-small\">";
            out += &(esc(&json!(if (get(&l, "lang").as_str() == Some("en")) { gb_datetime(l_v.get("created_at")) } else { locale_date(l_v.get("created_at"), false) })));
            out += "</td>\n              <td class=\"u-strong\">";
            out += &(esc(get(l_v, "agent_username")));
            out += "</td>\n              <td class=\"u-num u-danger\">";
            out += &(esc(&json!(if (get(l_v, "kind").as_str() == Some("admin_credit")) { money2(get(l_v, "amount")) } else { "-".to_string() })));
            out += "</td>\n              <td class=\"u-num u-success\">";
            out += &(esc(&json!(if (get(l_v, "kind").as_str() == Some("admin_debit")) { money2(get(l_v, "amount")) } else { "-".to_string() })));
            out += "</td>\n              <td class=\"u-num\">";
            out += &(esc(&json!(money2(get(l_v, "balance_after")))));
            out += "</td>\n            </tr>\n          ";
            }
            } else {
            out += "\n            <tr><td colspan=\"6\"><div class=\"ui-empty\">";
            out += &(te("agent_ledger_empty"));
            out += "</div></td></tr>\n          ";
            }
            out += "\n        </tbody>\n      </table>\n    </div>\n  </div>\n";
            } else if (v == "summary") {
            out += "\n  <form method=\"GET\" action=\"/admin/agents\" class=\"ui-card ui-card--pad u-mb-4 u-row u-row--wrap\">\n    <input type=\"hidden\" name=\"view\" value=\"";
            out += &(esc(&json!(v.clone())));
            out += "\">\n    <label class=\"ui-label\" for=\"agFrom\">";
            out += &(te("agent_range_from"));
            out += "</label>\n    <input id=\"agFrom\" class=\"ui-input\" type=\"date\" name=\"from\" value=\"";
            out += &(esc(get(get(&l, "range"), "from")));
            out += "\" max=\"";
            out += &(esc(get(get(&l, "range"), "today")));
            out += "\">\n    <label class=\"ui-label\" for=\"agTo\">";
            out += &(te("agent_range_to"));
            out += "</label>\n    <input id=\"agTo\" class=\"ui-input\" type=\"date\" name=\"to\" value=\"";
            out += &(esc(get(get(&l, "range"), "to")));
            out += "\" max=\"";
            out += &(esc(get(get(&l, "range"), "today")));
            out += "\">\n    <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-filter\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_range_apply"));
            out += "</button>\n  </form>\n\n  <div class=\"u-grid u-grid--kpi u-mb-4\">\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("agent_kpi_agents_users"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(or(get(&big_t, "agents"), "0"))));
            out += " · ";
            out += &(esc(&json!(or(get(&big_t, "usersCount"), "0"))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("agent_kpi_active_users"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(or(get(&big_t, "activeUsers"), "0"))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("agent_kpi_agents_balance"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(format!("৳{}", money2(get(&big_t, "agentsBalance"))))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("agent_users_balance"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(format!("৳{}", money2(get(&big_t, "usersBalance"))))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("agent_total_from_admin"));
            out += " / ";
            out += &(te("agent_total_to_admin"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(money2(get(&big_t, "fromAdmin")))));
            out += " / ";
            out += &(esc(&json!(money2(get(&big_t, "toAdmin")))));
            out += "</div></div>\n    <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("agent_col_given"));
            out += " / ";
            out += &(te("agent_col_taken"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(money2(get(&big_t, "given")))));
            out += " / ";
            out += &(esc(&json!(money2(get(&big_t, "taken")))));
            out += "</div></div>\n  </div>\n\n  ";
            if truthy(&split_v) {
            out += "\n  <div class=\"ui-card u-mb-4\">\n    <div class=\"ui-card__head\"><span><i class=\"fas fa-scale-balanced\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_pl_split_heading"));
            out += "</span></div>\n    <div class=\"ui-table-scroll\">\n      <table class=\"ui-table ui-table--cards\">\n        <thead><tr><th>";
            out += &(te("agent_col_group"));
            out += "</th><th>";
            out += &(te("bh_bet_amount"));
            out += "</th><th>";
            out += &(te("agent_col_paidout"));
            out += "</th><th>";
            out += &(te("agent_col_house_pl"));
            out += "</th></tr></thead>\n        <tbody>\n          <tr><td>";
            out += &(te("agent_group_normal"));
            out += "</td><td class=\"u-num\">";
            out += &(esc(&json!(money2(get(get(&split_v, "normalUsers"), "staked")))));
            out += "</td><td class=\"u-num\">";
            out += &(esc(&json!(money2(get(get(&split_v, "normalUsers"), "paidout")))));
            out += "</td><td class=\"u-num ";
            out += &(esc(&json!(if js_num(Some(get(get(&split_v, "normalUsers"), "profit"))) >= 0.0 { "u-success".to_string() } else { "u-danger".to_string() })));
            out += "\">";
            out += &(esc(&json!(({ let v = get(get(&split_v, "normalUsers"), "profit"); let x = js_num(Some(v)); format!("{}{}", if x >= 0.0 { "+" } else { "−" }, money2(&json!((if truthy(v) { x } else { 0.0 }).abs()))) }))));
            out += "</td></tr>\n          <tr><td>";
            out += &(te("agent_group_agent"));
            out += "</td><td class=\"u-num\">";
            out += &(esc(&json!(money2(get(get(&split_v, "agentUsers"), "staked")))));
            out += "</td><td class=\"u-num\">";
            out += &(esc(&json!(money2(get(get(&split_v, "agentUsers"), "paidout")))));
            out += "</td><td class=\"u-num ";
            out += &(esc(&json!(if js_num(Some(get(get(&split_v, "agentUsers"), "profit"))) >= 0.0 { "u-success".to_string() } else { "u-danger".to_string() })));
            out += "\">";
            out += &(esc(&json!(({ let v = get(get(&split_v, "agentUsers"), "profit"); let x = js_num(Some(v)); format!("{}{}", if x >= 0.0 { "+" } else { "−" }, money2(&json!((if truthy(v) { x } else { 0.0 }).abs()))) }))));
            out += "</td></tr>\n          <tr><td class=\"u-strong\">";
            out += &(te("agent_group_all"));
            out += "</td><td class=\"u-num u-strong\">";
            out += &(esc(&json!(money2(get(get(&split_v, "all"), "staked")))));
            out += "</td><td class=\"u-num u-strong\">";
            out += &(esc(&json!(money2(get(get(&split_v, "all"), "paidout")))));
            out += "</td><td class=\"u-num u-strong ";
            out += &(esc(&json!(if js_num(Some(get(get(&split_v, "all"), "profit"))) >= 0.0 { "u-success".to_string() } else { "u-danger".to_string() })));
            out += "\">";
            out += &(esc(&json!(({ let v = get(get(&split_v, "all"), "profit"); let x = js_num(Some(v)); format!("{}{}", if x >= 0.0 { "+" } else { "−" }, money2(&json!((if truthy(v) { x } else { 0.0 }).abs()))) }))));
            out += "</td></tr>\n        </tbody>\n      </table>\n    </div>\n    <p class=\"u-small\">";
            out += &(te("agent_pl_split_hint"));
            out += "</p>\n  </div>\n  ";
            }
            out += "\n\n";
            } else {
            out += "\n  ";
            if truthy(get(&l, "q")) {
            out += "\n  <div class=\"ui-card u-mb-4\">\n    <div class=\"ui-card__head\"><span><i class=\"fas fa-users\" aria-hidden=\"true\"></i> ";
            out += &(te("agent_search_users_heading"));
            out += " \"";
            out += &(esc(get(&l, "q")));
            out += "\" (";
            out += &(esc(&json!(get(&l, "foundUsers").as_array().map_or(0, |a| a.len()))));
            out += ")</span></div>\n    <div class=\"ui-table-scroll\">\n      <table class=\"ui-table adm-agtable\">\n        <thead><tr><th>";
            out += &(te("agent_col_user_id"));
            out += "</th><th>";
            out += &(te("agent_col_username"));
            out += "</th><th>";
            out += &(te("agent_col_agent"));
            out += "</th><th>";
            out += &(te("agent_col_status"));
            out += "</th><th class=\"u-num\">";
            out += &(te("agent_col_balance"));
            out += "</th><th>";
            out += &(te("agent_col_last_login"));
            out += "</th><th></th></tr></thead>\n        <tbody>\n          ";
            if (get(&l, "foundUsers").as_array().map_or(0, |a| a.len()) != 0) {
            for u in &get(&l, "foundUsers").as_array().cloned().unwrap_or_default() { let u = u;
            out += "\n            <tr>\n              <td class=\"u-mono\">#";
            out += &(esc(get(u, "id")));
            out += "</td>\n              <td class=\"u-strong\">";
            out += &(esc(get(u, "username")));
            out += "</td>\n              <td><a class=\"adm-agname\" href=\"/admin/agents/";
            out += &(esc(get(u, "agent_id")));
            out += "\">";
            out += &(esc(get(u, "agent_username")));
            out += "</a></td>\n              <td>";
            if truthy(get(u, "is_banned")) {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &(te("agent_status_blocked"));
            out += "</span>";
            } else {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &(te("agent_status_active"));
            out += "</span>";
            }
            out += "</td>\n              <td class=\"u-num\">";
            out += &(esc(&json!(money2(get(u, "coins")))));
            out += "</td>\n              <td class=\"u-small\">";
            out += &(esc(&json!(if truthy(get(u, "last_login")) { if (get(&l, "lang").as_str() == Some("en")) { gb_day(u.get("last_login")) } else { locale_day(u.get("last_login"), false) } } else { t("agent_never") })));
            out += "</td>\n              <td><a class=\"ui-btn ui-btn--sm ui-btn--soft-brand\" href=\"/admin/users/";
            out += &(esc(get(u, "id")));
            out += "\">";
            out += &(te("agent_open_btn"));
            out += "</a></td>\n            </tr>\n          ";
            }
            } else {
            out += "\n            <tr><td colspan=\"7\"><div class=\"ui-empty\">";
            out += &(te("agent_users_empty"));
            out += "</div></td></tr>\n          ";
            }
            out += "\n        </tbody>\n      </table>\n    </div>\n  </div>\n  ";
            }
            out += "\n  ";
            if !(((truthy(get(&l, "q")) && !((get(get(&l, "overview"), "rows").as_array().map_or(0, |a| a.len()) != 0))) && (get(&l, "foundUsers").as_array().map_or(0, |a| a.len()) != 0))) {
            out += "\n  <div class=\"ui-card\">\n    <div class=\"ui-card__head\"><span>";
            out += &(te("agent_list_heading"));
            out += " (";
            out += &(esc(&json!(get(get(&l, "overview"), "rows").as_array().map_or(0, |a| a.len()))));
            out += ")</span></div>\n    <div class=\"ui-table-scroll\">\n      <table class=\"ui-table adm-agtable adm-actable\">\n        <thead><tr>\n          <th>#</th><th>";
            out += &(te("agent_col_username"));
            out += "</th><th class=\"u-num\">";
            out += &(te("agent_col_balance"));
            out += "</th>\n          <th>";
            out += &(te("agent_credit_btn_short"));
            out += "</th><th>";
            out += &(te("agent_debit_btn_short"));
            out += "</th><th></th>\n        </tr></thead>\n        <tbody>\n          ";
            if (get(get(&l, "overview"), "rows").as_array().map_or(0, |a| a.len()) != 0) {
            for (i, a) in get(get(&l, "overview"), "rows").as_array().cloned().unwrap_or_default().iter().enumerate() { let i = i as i64; let a = a;
            let a_base = format!("/admin/agents/{}", text(get(a, "id")));
            out += "\n            <tr";
            if truthy(get(a, "isBlocked")) {
            out += " class=\"is-blocked\"";
            }
            out += ">\n              <td class=\"u-mono adm-sn\">";
            out += &(esc(&json!(num_str((i as f64 + 1.0)))));
            out += "</td>\n              <td class=\"u-strong\"><a class=\"adm-agname\" href=\"";
            out += &(esc(&json!(a_base.clone())));
            out += "?view=settings\" title=\"";
            out += &(te("agent_col_link"));
            out += "\">";
            out += &(esc(get(a, "username")));
            out += "</a>";
            if truthy(get(a, "isBlocked")) {
            out += " <span class=\"ui-badge ui-badge--danger\">";
            out += &(te("agent_status_blocked"));
            out += "</span>";
            }
            out += "</td>\n              <td class=\"u-num u-strong\">";
            out += &(esc(&json!(money2(get(a, "balance")))));
            out += "</td>\n              <td>\n                <form method=\"POST\" action=\"";
            out += &(esc(&json!(a_base.clone())));
            out += "/credit\" class=\"adm-rowform\">\n                  <input type=\"hidden\" name=\"back\" value=\"list\">\n                  <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" max=\"9999999\" required inputmode=\"numeric\" placeholder=\"0\" aria-label=\"";
            out += &(te("agent_col_amount"));
            out += "\">\n                  <button type=\"submit\" class=\"ui-btn ui-btn--success ui-btn--sm\">";
            out += &(te("agent_credit_btn_short"));
            out += "</button>\n                </form>\n              </td>\n              <td>\n                <form method=\"POST\" action=\"";
            out += &(esc(&json!(a_base.clone())));
            out += "/debit\" class=\"adm-rowform\">\n                  <input type=\"hidden\" name=\"back\" value=\"list\">\n                  <input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" max=\"9999999\" required inputmode=\"numeric\" placeholder=\"0\" aria-label=\"";
            out += &(te("agent_col_amount"));
            out += "\">\n                  <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--sm\">";
            out += &(te("agent_debit_btn_short"));
            out += "</button>\n                </form>\n              </td>\n              <td class=\"adm-rowacts\">\n                <form method=\"POST\" action=\"";
            out += &(esc(&json!(a_base.clone())));
            out += "/block\" data-confirm=\"";
            out += &(esc(&json!(if truthy(get(a, "isBlocked")) { t("agent_unblock_confirm") } else { t("agent_block_confirm") })));
            out += "\">\n                  <input type=\"hidden\" name=\"back\" value=\"list\">\n                  <input type=\"hidden\" name=\"blocked\" value=\"";
            out += &(esc(&json!(if truthy(get(a, "isBlocked")) { "0".to_string() } else { "1".to_string() })));
            out += "\">\n                  <button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--sm\">";
            out += &(esc(&json!(if truthy(get(a, "isBlocked")) { t("agent_unblock_btn") } else { t("agent_block_btn") })));
            out += "</button>\n                </form>\n                <form method=\"POST\" action=\"";
            out += &(esc(&json!(a_base.clone())));
            out += "/delete\" data-confirm=\"";
            out += &(te("agent_delete_confirm"));
            out += "\" data-confirm-danger>\n                  <button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--sm adm-del\">";
            out += &(te("agent_delete_btn"));
            out += "</button>\n                </form>\n              </td>\n            </tr>\n          ";
            }
            } else {
            out += "\n            <tr><td colspan=\"6\"><div class=\"ui-empty\">";
            out += &(te("agent_list_empty"));
            out += "</div></td></tr>\n          ";
            }
            out += "\n        </tbody>\n      </table>\n    </div>\n  </div>\n  ";
            }
            out += "\n";
            }
            out += "\n\n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose").clone()})));
            out += "\n";
            out
        }
        "admin-api-logs" => {
            let f = { let v = get(&l, "filters"); if truthy(v) { v.clone() } else { json!({}) } };
            let a = { let v = get(&l, "analytics");
                if truthy(v) { v.clone() } else { json!({"total_requests": 0, "success_count": 0, "error_count": 0, "avg_response_ms": 0, "max_response_ms": 0}) } };
            let qs_string = f.as_object().map(|o| o.iter()
                .map(|(k, v)| format!("{}={}", encode_uri(k), encode_uri(&or(v, ""))))
                .collect::<Vec<_>>().join("&")).unwrap_or_default();
            let fmt_date = |v: &Value| if truthy(v) { us_date(Some(v), false) } else { "-".to_string() };
            let status_badge = |code: &Value| { let c = js_num(Some(code));
                if (200.0..300.0).contains(&c) { format!("<span class=\"ui-badge ui-badge--success\">{}</span>", text(code)) }
                else if c >= 400.0 { format!("<span class=\"ui-badge ui-badge--danger\">{}</span>", text(code)) }
                else { format!("<span class=\"ui-badge ui-badge--neutral\">{}</span>", or(code, "-")) } };
            let mut rows = String::new();
            for row in get(&l, "logs").as_array().cloned().unwrap_or_default() {
                let row = &row;
                rows += &format!("<tr class=\"align-top\"><td class=\"is-muted\">#{}</td><td class=\"is-muted\">{}</td><td class=\"\"><span class=\"px-2 py-0.5 text-xs font-bold rounded u-bg-brand-soft u-brand border u-border-brand\">{}</span></td><td class=\"font-mono max-w-xs truncate is-muted u-mono\" title=\"{}\">{}</td><td class=\"\">{}</td><td class=\"is-muted\">{}</td><td class=\"font-mono is-muted u-mono\">{}</td><td class=\"is-muted\">{}</td><td class=\"is-muted\">{}</td></tr>",
                    text(get(row, "id")), fmt_date(get(row, "created_at")), esc_html_q(get(row, "method")),
                    esc_html_q(get(row, "endpoint")), esc_html_q(get(row, "endpoint")),
                    status_badge(get(row, "status_code")),
                    if !get(row, "response_time_ms").is_null() { format!("{}ms", text(get(row, "response_time_ms"))) } else { "-".to_string() },
                    esc_html_q(&json!(or(get(row, "ip"), "-"))),
                    esc_html_q(&json!(if truthy(get(row, "username")) { text(get(row, "username")) }
                        else if truthy(get(row, "user_id")) { format!("#{}", text(get(row, "user_id"))) } else { "-".to_string() })),
                    esc_html_q(&json!(if truthy(get(row, "api_key_name")) { text(get(row, "api_key_name")) }
                        else if truthy(get(row, "api_key_id")) { format!("#{}", text(get(row, "api_key_id"))) } else { "-".to_string() })));
            }
            if rows.is_empty() {
                rows = format!("<tr><td colspan=\"9\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aap_no_logs"));
            }
            let mut top_keys_html = String::new();
            for k in get(&l, "topKeys").as_array().cloned().unwrap_or_default() {
                top_keys_html += &format!("<div class=\"flex justify-between text-sm py-1.5 border-b u-border\"><span class=\"u-text-2\">{}</span><span class=\"font-semibold u-text-1\">{}</span></div>",
                    esc_html_q(get(&k, "name")), text(get(&k, "request_count")));
            }
            if top_keys_html.is_empty() {
                top_keys_html = format!("<div class=\"text-xs u-text-2 py-2\">{}</div>", t("adm_no_data"));
            }
            let api_key_options: String = get(&l, "apiKeys").as_array().cloned().unwrap_or_default().iter().map(|k|
                format!("<option value=\"{}\" {}>{}</option>", text(get(k, "id")),
                    if js_num(f.get("api_key_id")) == js_num(k.get("id")) && truthy(get(&f, "api_key_id")) { "selected" } else { "" },
                    esc_html_q(get(k, "name")))).collect();
            let mut out = String::new();
            out += "\n<div class=\"max-w-7xl mx-auto space-y-6\">\n    <div>\n        <p class=\"u-text-2 mt-1 text-sm\">";
            out += &(js_replace(&(t("aap_subtitle")), "{n}", &(or(get(&l, "total"), "0"))));
            out += "</p>\n    </div>\n\n    <div class=\"grid grid-cols-2 md:grid-cols-5 gap-4\">\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            out += &(t("ap5_total_requests"));
            out += "</div><div class=\"text-2xl font-bold u-text-1 mt-1\">";
            out += &(or(get(&a, "total_requests"), "0"));
            out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            out += &(t("ap5_success_2xx"));
            out += "</div><div class=\"text-2xl font-bold u-success mt-1\">";
            out += &(or(get(&a, "success_count"), "0"));
            out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            out += &(t("ap5_errors_4xx"));
            out += "</div><div class=\"text-2xl font-bold u-danger mt-1\">";
            out += &(or(get(&a, "error_count"), "0"));
            out += "</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            out += &(t("ap5_avg_response"));
            out += "</div><div class=\"text-2xl font-bold u-text-1 mt-1\">";
            out += &(num_str((if truthy(get(&a, "avg_response_ms")) { js_num(Some(get(&a, "avg_response_ms"))) } else { 0.0 }).round()));
            out += "ms</div></div>\n        <div class=\"ui-card p-5\"><div class=\"text-xs u-text-2 uppercase font-medium\">";
            out += &(t("ap5_max_response"));
            out += "</div><div class=\"text-2xl font-bold u-text-1 mt-1\">";
            out += &(or(get(&a, "max_response_ms"), "0"));
            out += "ms</div></div>\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 mb-2 text-sm\"><i class=\"fas fa-key u-brand mr-2\"></i>";
            out += &(t("aap_top_keys"));
            out += "</h3>\n        ";
            out += &(top_keys_html.clone());
            out += "\n    </div>\n\n    <form method=\"GET\" action=\"/admin/api-logs\" class=\"flex flex-wrap gap-3\">\n        <input type=\"text\" name=\"endpoint\" value=\"";
            out += &(esc_html_q(&json!(or(get(&f, "endpoint"), ""))));
            out += "\" placeholder=\"";
            out += &(t("aap_endpoint_search"));
            out += "\" class=\"ui-input w-40\">\n        <select name=\"method\" class=\"ui-select\">\n            <option value=\"\">";
            out += &(t("aap_all_method"));
            out += "</option>\n            <option value=\"GET\" ";
            out += &(if (get(&f, "method").as_str() == Some("GET")) { "selected".to_string() } else { "".to_string() });
            out += ">GET</option>\n            <option value=\"POST\" ";
            out += &(if (get(&f, "method").as_str() == Some("POST")) { "selected".to_string() } else { "".to_string() });
            out += ">POST</option>\n            <option value=\"PUT\" ";
            out += &(if (get(&f, "method").as_str() == Some("PUT")) { "selected".to_string() } else { "".to_string() });
            out += ">PUT</option>\n            <option value=\"DELETE\" ";
            out += &(if (get(&f, "method").as_str() == Some("DELETE")) { "selected".to_string() } else { "".to_string() });
            out += ">DELETE</option>\n        </select>\n        <input type=\"number\" name=\"status\" value=\"";
            out += &(esc_html_q(&json!(or(get(&f, "status"), ""))));
            out += "\" placeholder=\"";
            out += &(t("ap5_status"));
            out += "\" class=\"ui-input w-24\">\n        <input type=\"text\" name=\"ip\" value=\"";
            out += &(esc_html_q(&json!(or(get(&f, "ip"), ""))));
            out += "\" placeholder=\"IP\" class=\"ui-input w-36\">\n        <select name=\"api_key_id\" class=\"ui-select\">\n            <option value=\"\">";
            out += &(t("aap_all_key"));
            out += "</option>\n            ";
            out += &(api_key_options.clone());
            out += "\n        </select>\n        <input type=\"date\" name=\"from\" value=\"";
            out += &(esc_html_q(&json!(or(get(&f, "from"), ""))));
            out += "\" class=\"ui-input\">\n        <input type=\"date\" name=\"to\" value=\"";
            out += &(esc_html_q(&json!(or(get(&f, "to"), ""))));
            out += "\" class=\"ui-input\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
            out += &(t("ash_filter"));
            out += "</button>\n        <a href=\"/admin/api-logs/export.csv?";
            out += &(qs_string.clone());
            out += "\" class=\"ui-btn ui-btn--soft-success\"><i class=\"fas fa-download mr-1\"></i>";
            out += &(t("ap5_csv_export"));
            out += "</a>\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">ID</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_time"));
            out += "</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_method"));
            out += "</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_endpoint"));
            out += "</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_status"));
            out += "</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_time"));
            out += "</th>\n                    <th class=\"text-left is-muted\">IP</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_user"));
            out += "</th>\n                    <th class=\"text-left is-muted\">";
            out += &(t("ap5_api_key"));
            out += "</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">";
            out += &(rows.clone());
            out += "</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3\">\n        ";
            out += &(if (js_num(Some(get(&l, "page"))) > 1.0) { format!("{}{}{}{}{}{}{}", "<a href=\"/admin/api-logs?page=".to_string(), num_str((js_num(Some(get(&l, "page"))) - 1.0)), "&".to_string(), qs_string.clone(), "\" class=\"ui-btn ui-btn--secondary\">← ".to_string(), t("ash_prev_page"), "</a>".to_string()) } else { "".to_string() });
            out += "\n        <span class=\"px-4 py-2 text-sm u-text-2\">";
            out += &(js_replace(&(js_replace(&(t("ash_page_x_y")), "{page}", &(text(get(&l, "page"))))), "{pages}", &(text(get(&l, "totalPages")))));
            out += "</span>\n        ";
            out += &(if (js_num(Some(get(&l, "page"))) < js_num(Some(get(&l, "totalPages")))) { format!("{}{}{}{}{}{}{}", "<a href=\"/admin/api-logs?page=".to_string(), num_str((js_num(Some(get(&l, "page"))) + 1.0)), "&".to_string(), qs_string.clone(), "\" class=\"ui-btn ui-btn--secondary\">".to_string(), t("ash_next_page"), " →</a>".to_string()) } else { "".to_string() });
            out += "\n    </div>\n</div>\n";
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "api-logs", "title": t("ap5_api_usage_logs"), "active": "api-logs", "body": out}));
            format!("\n{out}\n")
        }
        "admin-chat" => {
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "chat", "part": "open", "title": json!(t("admin_title_support_chat")), "active": "chat", "pageHeader": {"phTitle": json!(t("ach_title")), "phSubtitle": json!(t("ach_sub"))}})));
            out += "\n  \n  \n  \n\n\n<div class=\"p-0\">\n    <!-- এক লাইনের সারাংশ (আগের চারটা বড় কার্ড মোবাইলে পুরো স্ক্রিন খেয়ে ফেলত — কথোপকথন নিচে লুকিয়ে যেত) -->\n    <div class=\"wa-topbar\">\n        <div class=\"wa-stats\">\n            <span class=\"wa-stat wa-stat--pending\" title=\"";
            out += &(te("admin_stat_pending_replies"));
            out += "\"><i class=\"fas fa-clock\"></i> ";
            out += &(te("admin_stat_pending_replies"));
            out += " <b id=\"stat-pending\">–</b></span>\n            <span class=\"wa-stat\" title=\"";
            out += &(te("admin_stat_active_chats"));
            out += "\"><i class=\"fas fa-headset\"></i> <b id=\"stat-active\">–</b></span>\n            <span class=\"wa-stat\" title=\"";
            out += &(te("admin_stat_resolved_today"));
            out += "\"><i class=\"fas fa-check-circle\"></i> <b id=\"stat-resolved\">–</b></span>\n            <span class=\"wa-stat\" title=\"";
            out += &(te("admin_stat_total_conversations"));
            out += "\"><i class=\"fas fa-comments\"></i> <b id=\"stat-total\">–</b></span>\n        </div>\n        <div class=\"wa-tools\">\n            <button data-chat-action=\"refresh\" class=\"ui-btn ui-btn--secondary ui-btn--sm\" aria-label=\"";
            out += &(te("admin_btn_refresh"));
            out += "\" title=\"";
            out += &(te("admin_btn_refresh"));
            out += "\"><i class=\"fas fa-sync-alt\"></i></button>\n            <button data-chat-action=\"export\" class=\"ui-btn ui-btn--secondary ui-btn--sm\" aria-label=\"";
            out += &(te("admin_btn_export_logs"));
            out += "\" title=\"";
            out += &(te("admin_btn_export_logs"));
            out += "\"><i class=\"fas fa-download\"></i></button>\n        </div>\n    </div>\n\n    <!-- Main Chat Layout -->\n    <div class=\"grid grid-cols-1 lg:grid-cols-12 gap-4 qq21-1\">\n        \n        <!-- Conversations Sidebar -->\n        <div id=\"conversations-panel\" class=\"lg:col-span-4 u-bg-elevated border u-border-strong u-r-card flex flex-col overflow-hidden\">\n            <div class=\"p-4 border-b u-border-strong\">\n                <div class=\"relative\">\n                    <input type=\"text\" id=\"search-conversation\" \n                           class=\"ui-input w-full\"\n                           placeholder=\"";
            out += &(te("admin_ph_search_username"));
            out += "\">\n                    <i class=\"fas fa-search absolute left-4 top-3.5 u-text-2\"></i>\n                </div>\n            </div>\n            \n            <div id=\"conversations-list\" class=\"flex-1 overflow-y-auto wa-list\">\n                <!-- Populated by JS -->\n            </div>\n        </div>\n\n        <!-- Chat Area -->\n        <div class=\"lg:col-span-5 u-bg-elevated border u-border-strong u-r-card flex flex-col overflow-hidden qq21-2\" id=\"chat-area\">\n            <!-- Chat Header -->\n            <div class=\"px-4 lg:px-5 py-4 border-b u-border-strong flex items-center justify-between gap-2 flex-wrap u-bg-elevated\">\n                <div class=\"flex items-center gap-3 min-w-0\">\n                    <button data-chat-action=\"back\" aria-label=\"";
            out += &(te("admin_chat_btn_back"));
            out += "\"\n                            class=\"ui-btn ui-btn--secondary lg:hidden w-9 h-9 flex-shrink-0\">\n                        <i class=\"fas fa-arrow-left\"></i>\n                    </button>\n                    <div class=\"w-10 h-10 u-bg-warning-soft rounded-full flex items-center justify-center flex-shrink-0\">\n                        <i class=\"fas fa-user u-warning\"></i>\n                    </div>\n                    <div>\n                        <div class=\"font-semibold u-text-1 truncate\" id=\"chat-header\">";
            out += &(te("admin_chat_select_conversation"));
            out += "</div>\n                        <div class=\"text-xs u-text-2\" id=\"chat-user-status\">";
            out += &(te("admin_chat_online_now"));
            out += "</div>\n                    </div>\n                </div>\n                <div class=\"flex items-center gap-2\">\n                    <button data-chat-action=\"accept-live\"\n                            id=\"btn-accept-live\"\n                            class=\"ui-btn ui-btn--soft-success ui-btn--sm gap-1.5 hidden\">\n                        <i class=\"fas fa-headset\"></i>\n                        <span>";
            out += &(te("admin_chat_btn_accept"));
            out += "</span>\n                    </button>\n                    <button data-chat-action=\"resolve-live\"\n                            id=\"btn-resolve-live\"\n                            class=\"ui-btn ui-btn--soft-brand ui-btn--sm gap-1.5 hidden\">\n                        <i class=\"fas fa-check\"></i>\n                        <span>";
            out += &(te("admin_chat_btn_resolve"));
            out += "</span>\n                    </button>\n                    <button data-chat-action=\"view-profile\" \n                            class=\"ui-btn ui-btn--secondary ui-btn--sm gap-1.5\">\n                        <i class=\"fas fa-user\"></i>\n                        <span>";
            out += &(te("admin_col_profile"));
            out += "</span>\n                    </button>\n                    <button data-chat-action=\"quick-ban\" \n                            class=\"ui-btn ui-btn--soft-danger ui-btn--sm gap-1.5\">\n                        <i class=\"fas fa-ban\"></i>\n                        <span>";
            out += &(te("admin_btn_ban"));
            out += "</span>\n                    </button>\n                </div>\n            </div>\n\n            <!-- Messages -->\n            <div id=\"messages\" class=\"flex-1 overflow-y-auto wa-messages\">\n                <!-- Messages populated by JS -->\n            </div>\n\n            <!-- Message Input -->\n            <div class=\"p-4 border-t u-border-strong u-bg-elevated\">\n                <div class=\"flex items-center gap-2\">\n                    <input type=\"text\" id=\"message-input\" \n                           class=\"ui-input flex-1\"\n                           placeholder=\"";
            out += &(te("admin_ph_type_reply"));
            out += "\">\n                    \n                    <button id=\"send-button\" aria-label=\"";
            out += &(te("admin_ui_send_message"));
            out += "\"\n                            class=\"ui-btn ui-btn--soft-warning w-11 h-11\">\n                        <i class=\"fas fa-paper-plane\"></i>\n                    </button>\n                </div>\n            </div>\n        </div>\n\n        <!-- No Chat Selected -->\n        <div class=\"lg:col-span-5 u-bg-elevated border u-border-strong u-r-card items-center justify-center chat-placeholder\" id=\"no-chat\">\n            <div class=\"text-center\">\n                <div class=\"mx-auto w-16 h-16 u-bg-elevated u-r-card flex items-center justify-center mb-4\">\n                    <i class=\"fas fa-comments text-3xl u-text-3\"></i>\n                </div>\n                <h4 class=\"u-text-1 font-semibold\">";
            out += &(te("admin_chat_none_selected"));
            out += "</h4>\n                <p class=\"u-text-2 text-sm mt-1\">";
            out += &(te("admin_chat_pick_user"));
            out += "</p>\n            </div>\n        </div>\n\n        <!-- Right Sidebar - User Info -->\n        <div class=\"lg:col-span-3 u-bg-elevated border u-border-strong u-r-card p-5 hidden lg:block\" id=\"user-info-panel\">\n            <div class=\"text-center mb-6\">\n                <div class=\"w-20 h-20 mx-auto u-bg-elevated rounded-full flex items-center justify-center mb-3\">\n                    <i class=\"fas fa-user text-4xl u-text-2\"></i>\n                </div>\n                <div class=\"font-bold text-lg u-text-1\" id=\"info-username\">—</div>\n                <div class=\"text-xs u-text-2\" id=\"info-userid\">";
            out += &(te("admin_chat_user_id"));
            out += ": —</div>\n            </div>\n\n            <div class=\"space-y-4 text-sm\">\n                <div class=\"flex justify-between py-2 border-b u-border-strong\">\n                    <span class=\"u-text-2\">";
            out += &(te("admin_col_joined"));
            out += "</span>\n                    <span class=\"u-text-1 font-medium\" id=\"info-joined\">—</span>\n                </div>\n                <div class=\"flex justify-between py-2 border-b u-border-strong\">\n                    <span class=\"u-text-2\">";
            out += &(te("admin_stat_total_bets"));
            out += "</span>\n                    <span class=\"u-text-1 font-medium\" id=\"info-bets\">—</span>\n                </div>\n                <div class=\"flex justify-between py-2 border-b u-border-strong\">\n                    <span class=\"u-text-2\">";
            out += &(te("admin_col_balance"));
            out += "</span>\n                    <span class=\"u-success font-semibold\" id=\"info-balance\">—</span>\n                </div>\n            </div>\n\n            <div class=\"mt-6 pt-4 border-t u-border-strong\">\n                <button data-chat-action=\"view-profile\" \n                        class=\"ui-btn ui-btn--secondary ui-btn--block\">\n                    ";
            out += &(te("admin_btn_view_full_profile"));
            out += "\n                </button>\n            </div>\n        </div>\n    </div>\n</div>\n\n<script src=\"/socket.io/socket.io.js\"></script>\n  <script src=\"/js/socket-client.js\"></script>\n<script type=\"application/json\" id=\"adminChatConfig\">";
            out += &(json_safe(json!({"adminId": get(get(&l, "user"), "id").clone(), "statusLabels": {"admin_chat_status_ai": json!(t("admin_chat_status_ai")), "admin_chat_status_waiting": json!(t("admin_chat_status_waiting")), "admin_chat_status_connected": json!(t("admin_chat_status_connected")), "admin_chat_status_resolved": json!(t("admin_chat_status_resolved"))}})));
            out += "</script>\n<script src=\"/js/admin-chat.js\"></script>\n  \n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose").clone()})));
            out += "\n";
            out
        }
        "admin-feature-flags" => {
            let tk = |key: &Value, fallback: &Value| if truthy(key) { t(&text(key)) }
                else if fallback.is_null() { String::new() } else { text(fallback) };
            let all_flags = get(&l, "flags").as_array().cloned().unwrap_or_default();
            let all_groups = get(&l, "groups").as_array().cloned().unwrap_or_default();
            let total_on = all_flags.iter().filter(|f| truthy(get(f, "enabled"))).count() as i64;
            let total_off = all_flags.len() as i64 - total_on;
            let toggle_cell = |f: &Value| {
                let on = truthy(get(f, "enabled"));
                let critical = ["deposit", "withdrawal", "sports_betting", "games", "live_chat"]
                    .contains(&get(f, "key").as_str().unwrap_or(""));
                let label = tk(get(f, "labelKey"), get(f, "label")).replace('"', "");
                let confirm_msg = if on && critical {
                    js_replace(&t("admin_ff_confirm_critical"), "{value}", &label)
                } else if on {
                    js_replace(&t("admin_ff_confirm_disable"), "{value}", &label)
                } else { String::new() };
                let onsubmit = if confirm_msg.is_empty() { String::new() }
                    else { format!(" data-confirm=\"{}\"", esc_html_q(&json!(confirm_msg))) };
                format!("<form class=\"js1\" method=\"POST\" action=\"/admin/feature-flags/{}/toggle\"{}><button type=\"submit\" aria-pressed=\"{}\" title=\"{}\" class=\"ff-toggle {}\"><span class=\"ff-dot\"></span><span class=\"ff-toggle-text\">{}</span></button></form>",
                    text(get(f, "id")), onsubmit, if on { "true" } else { "false" },
                    esc_html_q(&json!(t(if on { "admin_ff_click_to_disable" } else { "admin_ff_click_to_enable" }))),
                    if on { "ff-on" } else { "ff-off" }, if on { "ON" } else { "OFF" })
            };
            let flag_card = |f: &Value| {
                let on = truthy(get(f, "enabled"));
                let updated = if truthy(get(f, "updated_at")) { gb_datetime(f.get("updated_at")) } else { String::new() };
                let by = if truthy(get(f, "updated_by_username")) { esc_html_q(get(f, "updated_by_username")) } else { String::new() };
                let del = if truthy(get(f, "managed")) { String::new() } else {
                    format!("<form class=\"js1\" method=\"POST\" action=\"/admin/feature-flags/{}/delete\" data-confirm=\"{}\"><button type=\"submit\" class=\"ff-del\" aria-label=\"{}\" title=\"{}\">&times;</button></form>",
                        text(get(f, "id")), esc_html_q(&json!(t("admin_ff_confirm_delete"))),
                        esc_html_q(&json!(t("admin_ui_delete"))), esc_html_q(&json!(t("admin_ui_delete"))))
                };
                let desc = if truthy(get(f, "descriptionKey")) || truthy(get(f, "description")) {
                    format!("<div class=\"ff-desc\">{}</div>", esc_html_q(&json!(tk(get(f, "descriptionKey"), get(f, "description")))))
                } else { String::new() };
                let upd = if updated.is_empty() { String::new() } else {
                    format!("<div class=\"ff-updated\">{}: {}{}</div>", esc_html_q(&json!(t("admin_ff_last_modified"))),
                        esc_html_q(&json!(updated)), if by.is_empty() { String::new() } else { format!(" — {by}") })
                };
                format!("<div class=\"ff-card\" data-key=\"{}\" data-state=\"{}\" data-search=\"{}\"><div class=\"ff-card-main\"><div class=\"ff-icon\"><i class=\"fas {}\"></i></div><div class=\"ff-meta\"><div class=\"ff-label\">{}{}</div><div class=\"ff-key\">{}</div>{}{}</div></div><div class=\"ff-actions\">{}{}</div></div>",
                    esc_html_q(get(f, "key")), if on { "on" } else { "off" },
                    esc_html_q(&json!(format!("{} {} {}", text(get(f, "key")), tk(get(f, "labelKey"), get(f, "label")),
                        tk(get(f, "descriptionKey"), &json!(or(get(f, "description"), "")))).to_lowercase())),
                    esc_html_q(&json!(or(get(f, "icon"), "fa-flag"))),
                    esc_html_q(&json!(tk(get(f, "labelKey"), get(f, "label")))),
                    if truthy(get(f, "managed")) { String::new() }
                        else { format!("<span class=\"ff-custom\">{}</span>", esc_html_q(&json!(t("admin_ff_custom")))) },
                    esc_html_q(get(f, "key")), desc, upd, toggle_cell(f), del)
            };
            let mut group_html = String::new();
            for grp in &all_groups {
                let gflags = get(grp, "flags").as_array().cloned().unwrap_or_default();
                let on_count = gflags.iter().filter(|f| truthy(get(f, "enabled"))).count();
                let cards: String = gflags.iter().map(|f| flag_card(f)).collect();
                group_html += &format!("<section class=\"ff-group\" data-group=\"{}\"><h2 class=\"ff-group-title\">{}<span class=\"ff-group-count\">{}/{} {}</span></h2><div class=\"ff-grid\">{}</div></section>",
                    esc_html_q(get(grp, "category")),
                    esc_html_q(&json!(tk(get(grp, "labelKey"), get(grp, "label")))),
                    on_count, gflags.len(), esc_html_q(&json!(t("admin_ff_filter_on"))), cards);
            }
            if group_html.is_empty() {
                group_html = format!("<div class=\"ff-empty\">{}</div>", esc_html_q(&json!(t("admin_ff_none"))));
            }
            let mut out = String::new();
            out += "\n<div class=\"ff-wrap\">\n  <div class=\"ff-head\">\n    <div>\n      <p class=\"ff-sub\">";
            out += &(esc_html_q(&json!(t("admin_ff_subtitle"))));
            out += "</p>\n    </div>\n    <div class=\"ff-stats\">\n      <span class=\"ff-stat ff-stat-on\"><span class=\"ff-dot\"></span>";
            out += &(esc_html_q(&json!(js_replace(&(t("admin_ff_enabled_count")), "{value}", &(total_on.to_string())))));
            out += "</span>\n      <span class=\"ff-stat ff-stat-off\"><span class=\"ff-dot\"></span>";
            out += &(esc_html_q(&json!(js_replace(&(t("admin_ff_disabled_count")), "{value}", &(total_off.to_string())))));
            out += "</span>\n    </div>\n  </div>\n\n  ";
            out += &(if truthy(get(&l, "created")) { format!("{}{}{}", "<div class=\"ff-alert ff-alert-ok\">✅ ".to_string(), esc_html_q(&json!(t("admin_ff_created"))), "</div>".to_string()) } else { "".to_string() });
            out += "\n  ";
            out += &(if truthy(get(&l, "toggled")) { format!("{}{}{}", "<div class=\"ff-alert ff-alert-ok\">✅ ".to_string(), esc_html_q(&json!(t("admin_ff_saved"))), "</div>".to_string()) } else { "".to_string() });
            out += "\n  ";
            out += &(if truthy(get(&l, "error")) { format!("{}{}{}", "<div class=\"ff-alert ff-alert-err\">⚠️ ".to_string(), esc_html_q(get(&l, "error")), "</div>".to_string()) } else { "".to_string() });
            out += "\n\n  <div class=\"ff-controls\">\n    <div class=\"ff-search-wrap\">\n      <i class=\"fas fa-search\"></i>\n      <input class=\"ui-input\" type=\"search\" id=\"ffSearch\" placeholder=\"";
            out += &(esc_html_q(&json!(t("admin_ff_search_placeholder"))));
            out += "\" aria-label=\"";
            out += &(esc_html_q(&json!(t("admin_ff_search_label"))));
            out += "\">\n    </div>\n    <div class=\"ff-filters\" role=\"group\" aria-label=\"";
            out += &(esc_html_q(&json!(t("admin_ff_filter_group"))));
            out += "\">\n      <button type=\"button\" class=\"ff-filter active\" data-filter=\"all\">";
            out += &(esc_html_q(&json!(t("admin_ff_filter_all"))));
            out += "</button>\n      <button type=\"button\" class=\"ff-filter\" data-filter=\"on\">";
            out += &(esc_html_q(&json!(t("admin_ff_filter_on"))));
            out += "</button>\n      <button type=\"button\" class=\"ff-filter\" data-filter=\"off\">";
            out += &(esc_html_q(&json!(t("admin_ff_filter_off"))));
            out += "</button>\n    </div>\n  </div>\n\n  <div id=\"ffNoResult\" class=\"ff-empty js2\">";
            out += &(esc_html_q(&json!(t("admin_ff_no_result"))));
            out += "</div>\n\n  ";
            out += &(group_html.clone());
            out += "\n\n  <details class=\"ff-advanced\">\n    <summary>";
            out += &(esc_html_q(&json!(t("admin_ff_advanced"))));
            out += "</summary>\n    <p class=\"ff-advanced-note\">";
            out += &(esc_html_q(&json!(t("admin_ff_advanced_note"))));
            out += "</p>\n    <form method=\"POST\" action=\"/admin/feature-flags/create\" class=\"ff-create\">\n      <input class=\"ui-input\" type=\"text\" name=\"key\" placeholder=\"";
            out += &(esc_html_q(&json!(t("admin_ff_key_placeholder"))));
            out += "\" pattern=\"[a-z0-9_]{3,60}\" required aria-label=\"";
            out += &(t("ap5_key"));
            out += "\">\n      <input class=\"ui-input\" type=\"text\" name=\"label\" placeholder=\"";
            out += &(esc_html_q(&json!(t("admin_ff_label"))));
            out += "\" required aria-label=\"";
            out += &(esc_html_q(&json!(t("admin_ff_label"))));
            out += "\">\n      <select class=\"ui-select\" name=\"category\" required aria-label=\"";
            out += &(esc_html_q(&json!(t("admin_ff_category"))));
            out += "\">\n        <option value=\"gaming\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_gaming"))));
            out += "</option>\n        <option value=\"sports\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_sports"))));
            out += "</option>\n        <option value=\"wallet\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_wallet"))));
            out += "</option>\n        <option value=\"rewards\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_rewards"))));
            out += "</option>\n        <option value=\"communication\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_communication"))));
            out += "</option>\n        <option value=\"feature\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_feature"))));
            out += "</option>\n        <option value=\"maintenance\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_maintenance"))));
            out += "</option>\n        <option value=\"beta\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_beta"))));
            out += "</option>\n        <option value=\"security\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_security"))));
            out += "</option>\n        <option value=\"api\">";
            out += &(esc_html_q(&json!(t("admin_ff_cat_api"))));
            out += "</option>\n      </select>\n      <input class=\"ui-input\" type=\"text\" name=\"description\" placeholder=\"";
            out += &(esc_html_q(&json!(t("admin_ff_description_optional"))));
            out += "\" aria-label=\"";
            out += &(esc_html_q(&json!(t("admin_ff_description"))));
            out += "\">\n      <button type=\"submit\" class=\"ff-create-btn\">";
            out += &(esc_html_q(&json!(t("admin_ff_add"))));
            out += "</button>\n    </form>\n  </details>\n</div>\n\n\n<script src=\"/js/views/admin-feature-flags.js\"></script>\n";
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "feature-flags", "title": t("admin_ff_title"), "active": "features", "body": out}));
            format!("\n{out}\n")
        }
        "admin-leaderboard" => {
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "leaderboard", "part": "open", "title": json!(t("admin_title_leaderboard")), "active": "leaderboard", "pageHeader": {"phTitle": json!(t("adm_lb_title")), "phSubtitle": json!(t("adm_lb_subtitle"))}})));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if truthy(get(&l, "saved")) {
            out += "\n        <div class=\"ui-card dz25-1\">\n          <i class=\"fas fa-check-circle\"></i> ";
            out += &(te("admin_msg_updated_successfully"));
            out += "\n        </div>\n      ";
            }
            out += "\n      ";
            if truthy(get(&l, "saveError")) {
            out += "\n        <div class=\"ui-card dz25-2\">\n          <i class=\"fas fa-circle-exclamation\"></i> ";
            out += &(esc(get(&l, "saveError")));
            out += "\n        </div>\n      ";
            }
            out += "\n\n      <div class=\"u-grid u-grid--kpi dz25-3\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_users_role_user"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(get(&l, "total")));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_label_on_this_page"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(get(&l, "entries").as_array().map_or(0, |a| a.len()))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_public_top50"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz25-4\">50</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_current_month_contest"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz25-5\">";
            out += &(esc(&json!(or(get(get(&l, "contest"), "monthName"), "—"))));
            out += "</div></div>\n      </div>\n\n      <!-- ==================== পয়েন্ট লিডারবোর্ড: সার্চ/ফিল্টার ==================== -->\n      <div class=\"ui-card dz25-6\">\n        <form class=\"dz25-7\" method=\"GET\" action=\"/admin/leaderboard\">\n          <input class=\"ui-input dz25-8\" type=\"text\" name=\"search\" value=\"";
            out += &(esc(&json!(or(get(&l, "search"), ""))));
            out += "\" placeholder=\"";
            out += &(te("admin_ph_search_user_email_phone"));
            out += "\">\n          <select class=\"ui-select dz25-9\" name=\"status\">\n            <option value=\"\">";
            out += &(te("admin_filter_all_status"));
            out += "</option>\n            <option value=\"active\" ";
            out += &(esc(&json!(if (get(&l, "status").as_str() == Some("active")) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(te("admin_status_active_ranked"));
            out += "</option>\n            <option value=\"banned\" ";
            out += &(esc(&json!(if (get(&l, "status").as_str() == Some("banned")) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(te("admin_status_banned"));
            out += "</option>\n          </select>\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-search\"></i> ";
            out += &(te("admin_btn_search"));
            out += "</button>\n          ";
            if (truthy(get(&l, "search")) || truthy(get(&l, "status"))) {
            out += "\n            <a class=\"ui-btn\" href=\"/admin/leaderboard\">";
            out += &(te("admin_btn_reset"));
            out += "</a>\n          ";
            }
            out += "\n        </form>\n      </div>\n\n      <!-- ==================== পয়েন্ট লিডারবোর্ড: টেবিল ==================== -->\n      <div class=\"ui-card dz25-10\">\n        <div class=\"ui-card__head\">";
            out += &(esc(&json!(js_replace(&(t("adm_lb_points_ranking")), "{n}", &(text(get(&l, "total")))))));
            out += "</div>\n        <div class=\"dz25-11\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr>\n                <th>";
            out += &(te("admin_col_rank"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_user"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_points"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_coins"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_wins_total_bets"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_status"));
            out += "</th>\n                <th class=\"dz25-12\">";
            out += &(te("admin_col_action"));
            out += "</th>\n              </tr>\n            </thead>\n            <tbody>\n              ";
            if (truthy(get(&l, "entries")) && (get(&l, "entries").as_array().map_or(0, |a| a.len()) as f64 > 0.0)) {
            out += "\n                ";
            for u in &get(&l, "entries").as_array().cloned().unwrap_or_default() { let u = u;
            out += "\n                  <tr>\n                    <td>\n                      ";
            if truthy(get(u, "rank")) {
            out += "\n                        <span class=\"lb-rank ";
            out += &(esc(&json!(if (js_num(Some(get(u, "rank"))) == 1.0) { "lb-rank-1".to_string() } else { if (js_num(Some(get(u, "rank"))) == 2.0) { "lb-rank-2".to_string() } else { if (js_num(Some(get(u, "rank"))) == 3.0) { "lb-rank-3".to_string() } else { "".to_string() } } })));
            out += "\">#";
            out += &(esc(get(u, "rank")));
            out += "</span>\n                        ";
            if (js_num(Some(get(u, "rank"))) <= 50.0) {
            out += "\n                          <div class=\"dz25-13\">";
            out += &(te("admin_in_public_top50"));
            out += "</div>\n                        ";
            }
            out += "\n                      ";
            } else {
            out += "\n                        <span class=\"dz25-14\">—</span>\n                      ";
            }
            out += "\n                    </td>\n                    <td>\n                      <div class=\"dz25-15\">@";
            out += &(esc(get(u, "username")));
            out += "</div>\n                      <div class=\"dz25-16\">#";
            out += &(esc(get(u, "id")));
            if truthy(get(u, "email")) {
            out += " · ";
            out += &(esc(get(u, "email")));
            }
            out += "</div>\n                    </td>\n                    <td class=\"dz25-17\">";
            out += &(esc(&json!(locale_num(Some(&json!(if truthy(get(u, "total_points")) { js_num(Some(get(u, "total_points"))) } else { 0.0 })), true))));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(locale_num(Some(&json!(if truthy(get(u, "coins")) { js_num(Some(get(u, "coins"))) } else { 0.0 })), true))));
            out += "</td>\n                    <td>";
            out += &(esc(get(u, "wins")));
            out += " / ";
            out += &(esc(get(u, "total_bets")));
            out += "</td>\n                    <td>\n                      ";
            if truthy(get(u, "is_banned")) {
            out += "\n                        <span class=\"ui-badge ui-badge--danger\">";
            out += &(te("admin_status_banned"));
            out += "</span>\n                      ";
            } else {
            out += "\n                        <span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_status_active"));
            out += "</span>\n                      ";
            }
            out += "\n                    </td>\n                    <td class=\"dz25-18\">\n                      <a class=\"ui-btn ui-btn--sm\" href=\"/admin/users/";
            out += &(esc(get(u, "id")));
            out += "\">";
            out += &(te("admin_col_profile"));
            out += "</a>\n                      <form class=\"dz25-19\" method=\"POST\" action=\"/admin/leaderboard/";
            out += &(esc(get(u, "id")));
            out += "/toggle-ban\" data-confirm=\"";
            out += &(esc(&json!(js_replace(&(t("adm_lb_ban_confirm")), "{action}", &(if truthy(get(u, "is_banned")) { t("adm_unban") } else { t("adm_ban") })))));
            out += "\">\n                        <input type=\"hidden\" name=\"page\" value=\"";
            out += &(esc(get(&l, "page")));
            out += "\">\n                        <input type=\"hidden\" name=\"search\" value=\"";
            out += &(esc(&json!(or(get(&l, "search"), ""))));
            out += "\">\n                        <input type=\"hidden\" name=\"status\" value=\"";
            out += &(esc(&json!(or(get(&l, "status"), ""))));
            out += "\">\n                        <button type=\"submit\" class=\"ui-btn ui-btn--sm ";
            out += &(esc(&json!(if truthy(get(u, "is_banned")) { "ui-btn--soft-success".to_string() } else { "ui-btn--soft-danger".to_string() })));
            out += "\">";
            out += &(esc(&json!(if truthy(get(u, "is_banned")) { t("adm_unban") } else { t("adm_ban") })));
            out += "</button>\n                      </form>\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"7\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_users"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n      <div class=\"dz25-20\">\n        ";
            if (js_num(Some(get(&l, "page"))) > 1.0) {
            out += "\n          <a class=\"ui-btn\" href=\"/admin/leaderboard?page=";
            out += &(esc(&json!(num_str((js_num(Some(get(&l, "page"))) - 1.0)))));
            out += "&search=";
            out += &(esc(&json!(encode_uri(&(or(get(&l, "search"), ""))))));
            out += "&status=";
            out += &(esc(&json!(or(get(&l, "status"), ""))));
            out += "\">&larr; ";
            out += &(te("admin_pagination_prev"));
            out += "</a>\n        ";
            }
            out += "\n        <span class=\"dz25-21\">";
            out += &(te("adm_page_word"));
            out += " ";
            out += &(esc(get(&l, "page")));
            out += " / ";
            out += &(esc(get(&l, "totalPages")));
            out += "</span>\n        ";
            if (js_num(Some(get(&l, "page"))) < js_num(Some(get(&l, "totalPages")))) {
            out += "\n          <a class=\"ui-btn\" href=\"/admin/leaderboard?page=";
            out += &(esc(&json!(num_str((js_num(Some(get(&l, "page"))) + 1.0)))));
            out += "&search=";
            out += &(esc(&json!(encode_uri(&(or(get(&l, "search"), ""))))));
            out += "&status=";
            out += &(esc(&json!(or(get(&l, "status"), ""))));
            out += "\">";
            out += &(te("admin_pagination_next"));
            out += " &rarr;</a>\n        ";
            }
            out += "\n      </div>\n\n      <!-- ==================== রেফারেল কনটেস্ট (প্রাইজ/রিওয়ার্ড) ==================== -->\n      <div class=\"ui-card dz25-10\">\n        <div class=\"ui-card__head\">\n          ";
            out += &(te("adm_lb_contest_month"));
            if truthy(get(get(&l, "contest"), "monthName")) {
            out += " — ";
            out += &(esc(get(get(&l, "contest"), "monthName")));
            }
            out += "\n          <a href=\"/admin/leaderboard/contest/payouts\" class=\"ui-btn ui-btn--sm dz25-22\"><i class=\"fas fa-money-check-dollar\"></i> ";
            out += &(te("admin_payout_tracking"));
            out += "</a>\n          <button type=\"button\" class=\"ui-btn ui-btn--sm dz25-23\" data-load-history><i class=\"fas fa-clock-rotate-left\"></i> ";
            out += &(te("admin_previous_months"));
            out += "</button>\n        </div>\n        <div class=\"dz25-11\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr><th>";
            out += &(te("admin_col_rank"));
            out += "</th><th>";
            out += &(te("admin_col_user"));
            out += "</th><th>";
            out += &(te("admin_col_referrals"));
            out += "</th><th>";
            out += &(te("admin_col_prize"));
            out += "</th></tr>\n            </thead>\n            <tbody>\n              ";
            if (truthy(get(get(&l, "contest"), "leaders")) && (get(get(&l, "contest"), "leaders").as_array().map_or(0, |a| a.len()) as f64 > 0.0)) {
            out += "\n                ";
            for l_v in &get(get(&l, "contest"), "leaders").as_array().cloned().unwrap_or_default() { let l_v = l_v;
            out += "\n                  <tr>\n                    <td class=\"lb-rank ";
            out += &(esc(&json!(if (js_num(Some(get(l_v, "rank"))) == 1.0) { "lb-rank-1".to_string() } else { if (js_num(Some(get(l_v, "rank"))) == 2.0) { "lb-rank-2".to_string() } else { if (js_num(Some(get(l_v, "rank"))) == 3.0) { "lb-rank-3".to_string() } else { "".to_string() } } })));
            out += "\">#";
            out += &(esc(get(l_v, "rank")));
            out += "</td>\n                    <td>@";
            out += &(esc(get(l_v, "username")));
            out += "</td>\n                    <td>";
            out += &(esc(get(l_v, "referrals")));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(or(get(l_v, "prize"), "—"))));
            out += "</td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"4\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_month_referrals"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n        <div class=\"dz25-24\" id=\"contestHistory\"></div>\n      </div>\n\n    \n  \n\n  <script src=\"/js/views/admin-leaderboard.js\"></script>\n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose").clone()})));
            out += "\n";
            out
        }
        "admin-logs" => {
            let filters_v = get(&l, "filters").clone();
            let qs_export = filters_v.as_object().map(|o| o.iter()
                .filter(|(_, v)| !v.is_null() && v.as_str() != Some(""))
                .map(|(k, v)| format!("{}={}", encode_uri(k), encode_uri(&text(v))))
                .collect::<Vec<_>>().join("&")).unwrap_or_default();
            let qs = |p: i64| { let mut parts: Vec<String> = filters_v.as_object().map(|o| o.iter()
                .filter(|(_, v)| !v.is_null() && v.as_str() != Some(""))
                .map(|(k, v)| format!("{}={}", encode_uri(k), encode_uri(&text(v)))).collect()).unwrap_or_default();
                if let Some(slot) = parts.iter_mut().find(|s| s.starts_with("page=")) { *slot = format!("page={p}"); }
                else { parts.push(format!("page={p}")); }
                parts.join("&") };
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "logs", "part": "open", "title": json!(t("admin_title_log_viewer")), "active": "logs", "pageHeader": {"phTitle": "Unified Log Viewer", "phSubtitle": json!(t("alg_sub"))}})));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if (((l.get("success").is_some()) && truthy(get(&l, "success"))) && (get(&l, "success").as_array().map_or(0, |a| a.len()) != 0)) {
            out += "\n        ";
            for m in &get(&l, "success").as_array().cloned().unwrap_or_default() { let m = m;
            out += "<div class=\"flash-box flash-success\">";
            out += &(esc(m));
            out += "</div>";
            }
            out += "\n      ";
            }
            out += "\n      ";
            if (((l.get("error").is_some()) && truthy(get(&l, "error"))) && (get(&l, "error").as_array().map_or(0, |a| a.len()) != 0)) {
            out += "\n        ";
            for m in &get(&l, "error").as_array().cloned().unwrap_or_default() { let m = m;
            out += "<div class=\"flash-box flash-error\">";
            out += &(esc(m));
            out += "</div>";
            }
            out += "\n      ";
            }
            out += "\n\n      <div class=\"u-grid u-grid--kpi dz31-1\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_logs"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz31-2\">";
            out += &(esc(&json!(num_str(get(&l, "categoryCounts").as_array().cloned().unwrap_or_default().iter().map(|c| { let c = c; js_num(Some(get(c, "count"))) }).sum::<f64>()))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_severity_critical"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz31-3\">";
            out += &(esc(&json!(num_str(get(&l, "severityCounts").as_array().cloned().unwrap_or_default().iter().find(|s| get(s, "severity").as_str() == Some("critical")).map_or(0.0, |s| js_num(s.get("count")))))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_severity_warning"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz31-2\">";
            out += &(esc(&json!(num_str(get(&l, "severityCounts").as_array().cloned().unwrap_or_default().iter().find(|s| get(s, "severity").as_str() == Some("warning")).map_or(0.0, |s| js_num(s.get("count")))))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_filtered_results"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz31-4\">";
            out += &(esc(get(&l, "total")));
            out += "</div></div>\n      </div>\n\n      <div class=\"ui-card dz31-1\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_filter_search_heading"));
            out += "</div>\n        <form method=\"GET\" action=\"/admin/logs\" class=\"log-filter-form\">\n          <div>\n            <label>";
            out += &(te("admin_col_category"));
            out += "</label>\n            <select class=\"ui-select\" name=\"category\">\n              <option value=\"\">";
            out += &(te("admin_filter_all"));
            out += "</option>\n              ";
            for c in &get(&l, "categories").as_array().cloned().unwrap_or_default() { let c = c;
            out += "<option value=\"";
            out += &(esc(c));
            out += "\" ";
            out += &(esc(&json!(if strict_eq(filters_v.get("category"), Some(c)) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(esc(c));
            out += "</option>";
            }
            out += "\n            </select>\n          </div>\n          <div>\n            <label>";
            out += &(te("admin_col_severity"));
            out += "</label>\n            <select class=\"ui-select\" name=\"severity\">\n              <option value=\"\">";
            out += &(te("admin_filter_all"));
            out += "</option>\n              ";
            for s in &get(&l, "severities").as_array().cloned().unwrap_or_default() { let s = s;
            out += "<option value=\"";
            out += &(esc(s));
            out += "\" ";
            out += &(esc(&json!(if strict_eq(filters_v.get("severity"), Some(s)) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(esc(s));
            out += "</option>";
            }
            out += "\n            </select>\n          </div>\n          <div>\n            <label>";
            out += &(te("admin_col_actor_type"));
            out += "</label>\n            <select class=\"ui-select\" name=\"actor_type\">\n              <option value=\"\">";
            out += &(te("admin_filter_all"));
            out += "</option>\n              <option value=\"admin\" ";
            out += &(esc(&json!(if (get(&filters_v, "actorType").as_str() == Some("admin")) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(te("admin_role_admin"));
            out += "</option>\n              <option value=\"user\" ";
            out += &(esc(&json!(if (get(&filters_v, "actorType").as_str() == Some("user")) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(te("admin_role_user"));
            out += "</option>\n              <option value=\"system\" ";
            out += &(esc(&json!(if (get(&filters_v, "actorType").as_str() == Some("system")) { "selected".to_string() } else { "".to_string() })));
            out += ">";
            out += &(te("admin_actor_system"));
            out += "</option>\n            </select>\n          </div>\n          <div><label>";
            out += &(te("admin_col_actor_user_id"));
            out += "</label><input class=\"ui-input\" type=\"number\" name=\"actor_id\" value=\"";
            out += &(esc(&json!(or(get(&filters_v, "actorId"), ""))));
            out += "\"></div>\n          <div><label>";
            out += &(te("admin_field_date_from"));
            out += "</label><input class=\"ui-input\" type=\"date\" name=\"date_from\" value=\"";
            out += &(esc(&json!(or(get(&filters_v, "dateFrom"), ""))));
            out += "\"></div>\n          <div><label>";
            out += &(te("admin_field_date_to"));
            out += "</label><input class=\"ui-input\" type=\"date\" name=\"date_to\" value=\"";
            out += &(esc(&json!(or(get(&filters_v, "dateTo"), ""))));
            out += "\"></div>\n          <div class=\"dz31-5\"><label>";
            out += &(te("admin_field_search_log"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"search\" value=\"";
            out += &(esc(&json!(or(get(&filters_v, "search"), ""))));
            out += "\" placeholder=\"";
            out += &(te("admin_ph_any_word"));
            out += "\"></div>\n          <div class=\"log-filter-actions\">\n            <button type=\"submit\" class=\"ui-btn--sm dz31-6\"><i class=\"fas fa-filter\"></i> ";
            out += &(te("admin_btn_apply_filter"));
            out += "</button>\n            <a class=\"dz31-7\" href=\"/admin/logs\">";
            out += &(te("admin_btn_reset"));
            out += "</a>\n          </div>\n        </form>\n        <div class=\"dz31-8\">\n          <a class=\"dz31-9\" href=\"/admin/logs/export?";
            out += &(esc(&json!(qs_export.clone())));
            out += "\">\n            <i class=\"fas fa-file-csv\"></i> ";
            out += &(te("admin_btn_export_csv_filtered"));
            out += "\n          </a>\n        </div>\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(esc(&json!(js_replace(&(js_replace(&(js_replace(&(t("alg_entries")), "{n}", &(text(get(&l, "total"))))), "{page}", &(text(get(&l, "page"))))), "{pages}", &(text(get(&l, "totalPages")))))));
            out += "</div>\n        <div class=\"dz31-10\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr><th>";
            out += &(te("admin_col_time"));
            out += "</th><th>";
            out += &(te("admin_col_category"));
            out += "</th><th>";
            out += &(te("admin_col_severity"));
            out += "</th><th>";
            out += &(te("admin_col_actor"));
            out += "</th><th>";
            out += &(te("admin_col_action"));
            out += "</th><th>";
            out += &(te("admin_col_resource"));
            out += "</th><th>IP</th><th>";
            out += &(te("admin_col_metadata"));
            out += "</th></tr>\n            </thead>\n            <tbody>\n              ";
            if (truthy(get(&l, "logs")) && (get(&l, "logs").as_array().map_or(0, |a| a.len()) as f64 > 0.0)) {
            out += "\n                ";
            for l_v in &get(&l, "logs").as_array().cloned().unwrap_or_default() { let l_v = l_v;
            out += "\n                  <tr>\n                    <td class=\"dz31-11\">";
            out += &(esc(&json!(if (get(&l, "lang").as_str() == Some("en")) { gb_datetime(l_v.get("created_at")) } else { locale_date(l_v.get("created_at"), false) })));
            out += "</td>\n                    <td><span class=\"badge-cat\">";
            out += &(esc(get(l_v, "category")));
            out += "</span></td>\n                    <td><span class=\"ui-badge ";
            out += &(esc(&json!(if (get(l_v, "severity").as_str() == Some("critical")) { "ui-badge--danger".to_string() } else { if (get(l_v, "severity").as_str() == Some("warning")) { "ui-badge--warning".to_string() } else { "ui-badge--success".to_string() } })));
            out += "\">";
            out += &(esc(get(l_v, "severity")));
            out += "</span></td>\n                    <td class=\"dz31-12\">\n                      ";
            out += &(esc(get(l_v, "actor_type")));
            if truthy(get(l_v, "actor_username")) {
            out += " — @";
            out += &(esc(get(l_v, "actor_username")));
            }
            if truthy(get(l_v, "actor_id")) {
            out += " (#";
            out += &(esc(get(l_v, "actor_id")));
            out += ")";
            }
            out += "\n                    </td>\n                    <td class=\"dz31-13\">";
            out += &(esc(get(l_v, "action")));
            out += "</td>\n                    <td class=\"dz31-12\">";
            out += &(esc(&json!(or(get(l_v, "resource_type"), ""))));
            if truthy(get(l_v, "resource_id")) {
            out += " #";
            out += &(esc(get(l_v, "resource_id")));
            }
            out += "</td>\n                    <td class=\"dz31-12\">";
            out += &(esc(&json!(or(get(l_v, "ip_address"), "—"))));
            out += "</td>\n                    <td class=\"dz31-14\">\n                      ";
            out += &(esc(&json!(if truthy(get(l_v, "metadata")) { slice_utf16(&(js_json(get(l_v, "metadata"))), 200) } else { "".to_string() })));
            out += "\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td class=\"dz31-15\" colspan=\"8\">";
            out += &(te("admin_empty_logs"));
            out += "</td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n        ";
            if (js_num(Some(get(&l, "totalPages"))) > 1.0) {
            out += "\n          ";
            out += "\n          <div class=\"dz31-16\">\n            ";
            for p in (1.0 as i64)..=(js_num(Some(get(&l, "totalPages"))) as i64) {
            out += "\n              <a href=\"/admin/logs?";
            out += &(esc(&json!(qs(p))));
            out += "\" class=\"ui-pager__btn";
            out += &(esc(&json!(if (p.to_string() == text(get(&l, "page"))) { " is-current".to_string() } else { "".to_string() })));
            out += "\"";
            out += &(if (p.to_string() == text(get(&l, "page"))) { " aria-current=\"page\"".to_string() } else { "".to_string() });
            out += ">";
            out += &(esc(&json!(p.to_string())));
            out += "</a>\n            ";
            }
            out += "\n          </div>\n        ";
            }
            out += "\n      </div>\n\n      <div class=\"ui-card dz31-17\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_category_breakdown"));
            out += "</div>\n        <div class=\"dz31-10\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>";
            out += &(te("admin_col_category"));
            out += "</th><th>";
            out += &(te("admin_label_total"));
            out += "</th></tr></thead>\n            <tbody>\n              ";
            for c in &get(&l, "categoryCounts").as_array().cloned().unwrap_or_default() { let c = c;
            out += "\n                <tr><td><span class=\"badge-cat\">";
            out += &(esc(get(c, "category")));
            out += "</span></td><td>";
            out += &(esc(get(c, "count")));
            out += "</td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n    \n  \n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose").clone()})));
            out += "\n";
            out
        }
        "admin-vip" => {
            let mut out = String::new();
            out += &(admin_layout(root, &l, lang, stamp, json!({"pageId": "vip", "part": "open", "title": json!(t("admin_title_vip")), "active": "vip", "pageHeader": {"phTitle": json!(t("avp_title")), "phSubtitle": json!(t("avp_sub"))}})));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if (((l.get("success").is_some()) && truthy(get(&l, "success"))) && (get(&l, "success").as_array().map_or(0, |a| a.len()) != 0)) {
            out += "\n        ";
            for m in &get(&l, "success").as_array().cloned().unwrap_or_default() { let m = m;
            out += "<div class=\"flash-box flash-success\">";
            out += &(esc(m));
            out += "</div>";
            }
            out += "\n      ";
            }
            out += "\n      ";
            if (((l.get("error").is_some()) && truthy(get(&l, "error"))) && (get(&l, "error").as_array().map_or(0, |a| a.len()) != 0)) {
            out += "\n        ";
            for m in &get(&l, "error").as_array().cloned().unwrap_or_default() { let m = m;
            out += "<div class=\"flash-box flash-error\">";
            out += &(esc(m));
            out += "</div>";
            }
            out += "\n      ";
            }
            out += "\n\n      <!-- ==================== Analytics Dashboard ==================== -->\n      <div class=\"u-grid u-grid--kpi dz23-1\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_vip_levels"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz23-2\">";
            out += &(esc(&json!(get(&l, "levels").as_array().map_or(0, |a| a.len()))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_users_all_levels"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz23-3\">";
            out += &(esc(&json!(num_str(get(get(&l, "analytics"), "perLevel").as_array().cloned().unwrap_or_default().iter().map(|l| { let l = l; js_num(Some(get(l, "userCount"))) }).sum::<f64>()))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_upgrades"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz23-4\">";
            out += &(esc(&json!(num_str(get(get(&l, "analytics"), "upgradeStats").as_array().cloned().unwrap_or_default().iter().map(|u| { let u = u; js_num(Some(get(u, "upgradeCount"))) }).sum::<f64>()))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_total_vip_bonus"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz23-5\">";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(get(&l, "analytics"), "grandTotalBonus")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</div></div>\n      </div>\n\n      <div class=\"ui-card dz23-6\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_stats_per_level"));
            out += " <a class=\"dz23-7\" href=\"/admin/vip/history\"><i class=\"fas fa-history\"></i> ";
            out += &(te("admin_btn_view_full_history"));
            out += "</a></div>\n        <div class=\"dz23-8\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead>\n              <tr>\n                <th>";
            out += &(te("admin_col_level"));
            out += "</th><th>";
            out += &(te("admin_col_user_count"));
            out += "</th><th>";
            out += &(te("admin_col_total_turnover"));
            out += "</th>\n                <th>";
            out += &(te("admin_col_upgrade_bonus_paid"));
            out += "</th><th>";
            out += &(te("admin_col_daily_bonus_paid"));
            out += "</th><th>";
            out += &(te("admin_col_weekly"));
            out += "</th><th>";
            out += &(te("admin_col_monthly"));
            out += "</th><th>";
            out += &(te("admin_col_cashback"));
            out += "</th>\n              </tr>\n            </thead>\n            <tbody>\n              ";
            for l_v in &get(get(&l, "analytics"), "perLevel").as_array().cloned().unwrap_or_default() { let l_v = l_v;
            out += "\n                <tr>\n                  <td class=\"dz23-9\">";
            out += &(esc(get(l_v, "icon")));
            out += " ";
            out += &(esc(get(l_v, "name")));
            out += " (";
            out += &(esc(get(l_v, "level")));
            out += ")</td>\n                  <td>";
            out += &(esc(get(l_v, "userCount")));
            out += "</td>\n                  <td>";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(l_v, "totalTurnover")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</td>\n                  <td>";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(l_v, "totalUpgradeBonus")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</td>\n                  <td>";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(l_v, "totalDailyBonus")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</td>\n                  <td>";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(l_v, "totalWeeklyBonus")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</td>\n                  <td>";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(l_v, "totalMonthlyBonus")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</td>\n                  <td>";
            out += &(esc(&json!(locale_num(Some(&json!((js_num(Some(get(l_v, "totalCashback")))).round())), (get(&l, "lang").as_str() == Some("en"))))));
            out += "</td>\n                </tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n      <!-- ==================== Level Management (CRUD) ==================== -->\n      <div class=\"ui-card__head dz23-10\">";
            out += &(te("admin_vip_level_management"));
            out += "</div>\n\n      ";
            for l_v in &get(&l, "levels").as_array().cloned().unwrap_or_default() { let l_v = l_v;
            out += "\n        <div class=\"vip-level-card ";
            out += &(esc(&json!(if (get(l_v, "is_active") == &json!(false)) { "inactive".to_string() } else { "".to_string() })));
            out += "\">\n          <form method=\"POST\" action=\"/admin/vip/save\">\n            <input type=\"hidden\" name=\"level\" value=\"";
            out += &(esc(get(l_v, "level")));
            out += "\">\n            <div class=\"dz23-11\">\n              <div class=\"dz23-12\">";
            out += &(esc(&json!(or(get(l_v, "icon"), "👑"))));
            out += " ";
            out += &(te("loy_level"));
            out += " ";
            out += &(esc(get(l_v, "level")));
            out += " ";
            if (get(l_v, "is_active") == &json!(false)) {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &(te("admin_status_inactive"));
            out += "</span>";
            } else {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_status_active"));
            out += "</span>";
            }
            out += "</div>\n              <button type=\"submit\" class=\"ui-btn ui-btn--primary dz23-13\"><i class=\"fas fa-save\"></i> ";
            out += &(te("admin_btn_save"));
            out += "</button>\n            </div>\n            <div class=\"vip-form-grid\">\n              <div><label>";
            out += &(te("admin_col_name"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"name\" value=\"";
            out += &(esc(get(l_v, "name")));
            out += "\" required></div>\n              <div><label>";
            out += &(te("admin_field_icon_emoji"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"icon\" value=\"";
            out += &(esc(&json!(or(get(l_v, "icon"), "👑"))));
            out += "\"></div>\n              <div><label>";
            out += &(te("admin_field_min_turnover"));
            out += "</label><input class=\"ui-input\" type=\"number\" step=\"0.01\" name=\"min_turnover\" value=\"";
            out += &(esc(get(l_v, "min_turnover")));
            out += "\"></div>\n              <div><label>";
            out += &(te("admin_field_upgrade_bonus"));
            out += "</label><input class=\"ui-input\" type=\"number\" step=\"0.01\" name=\"upgrade_bonus\" value=\"";
            out += &(esc(get(l_v, "upgrade_bonus")));
            out += "\"></div>\n            </div>\n            <div class=\"vip-toggle-row\">\n              <label class=\"dz23-16\">\n                <input type=\"checkbox\" name=\"is_active\" ";
            out += &(esc(&json!(if !(get(l_v, "is_active") == &json!(false)) { "checked".to_string() } else { "".to_string() })));
            out += "> ";
            out += &(te("admin_field_level_active"));
            out += "\n              </label>\n            </div>\n          </form>\n        </div>\n      ";
            }
            out += "\n\n      <div class=\"vip-level-card\">\n        <div class=\"dz23-17\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("admin_vip_add_level_heading"));
            out += "</div>\n        <form method=\"POST\" action=\"/admin/vip/save\">\n          <div class=\"vip-form-grid\">\n            <div><label>";
            out += &(te("admin_field_level_number"));
            out += "</label><input class=\"ui-input\" type=\"number\" name=\"level\" required></div>\n            <div><label>";
            out += &(te("admin_col_name"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"name\" required></div>\n            <div><label>";
            out += &(te("admin_col_icon"));
            out += "</label><input class=\"ui-input\" type=\"text\" name=\"icon\" value=\"🏆\"></div>\n            <div><label>";
            out += &(te("admin_field_min_turnover"));
            out += "</label><input class=\"ui-input\" type=\"number\" step=\"0.01\" name=\"min_turnover\" value=\"0\"></div>\n            <div><label>";
            out += &(te("admin_field_upgrade_bonus"));
            out += "</label><input class=\"ui-input\" type=\"number\" step=\"0.01\" name=\"upgrade_bonus\" value=\"0\"></div>\n          </div>\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary dz23-14\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("admin_btn_create_level"));
            out += "</button>\n        </form>\n      </div>\n\n    \n  \n";
            out += &(admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose").clone()})));
            out += "\n";
            out
        }
        _ => String::new(),
    }
}

}