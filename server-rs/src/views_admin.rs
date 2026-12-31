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