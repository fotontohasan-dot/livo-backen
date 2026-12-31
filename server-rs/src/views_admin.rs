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
            body += &(get(&l, "types").as_array().cloned().unwrap_or_default().iter().map(|type_| format!("{}{}", "<option value=\"".to_string(), format!("{}{}", text(type_), format!("{}{}", "\" ".to_string(), format!("{}{}", (if strict_eq(Some(get(&f, "type")), Some(type_)) { "selected".to_string() } else { "".to_string() }), format!("{}{}", ">".to_string(), format!("{}{}", text(type_), "</option>".to_string()))))))).collect::<String>());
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
