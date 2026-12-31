//! ছোট EJS partial এখন native Rust-এ। include() আগের মতোই; __read shim দিয়ে Rust render ডাকে।
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, OnceLock};
#[path = "views_user.rs"]
mod views_user;
#[path = "views_admin.rs"]
mod views_admin;
#[path = "views_agent.rs"]
mod views_agent;
#[path = "views_payment.rs"]
mod views_payment;

/// (views/ থেকে পথ, নাম)
const CONVERTED: &[(&str, &str)] = &[
    ("partials/flash.ejs", "flash"),
    ("agent/partials-flash.ejs", "agent-flash"),
    ("admin/partials/sms-2fa.ejs", "sms-2fa"),
    ("admin/partials/ui/status-dot.ejs", "status-dot"),
    ("admin/partials/ui/money.ejs", "money"),
    ("admin/partials/ui/trx.ejs", "trx"),
    ("admin/partials/ui/empty-state.ejs", "empty-state"),
    ("admin/partials/ui/badge.ejs", "badge"),
    ("admin/partials/ui/card.ejs", "card"),
    ("partials/reward-modal-assets.ejs", "reward-modal-assets"),
    ("partials/profile-modal-assets.ejs", "profile-modal-assets"),
    ("admin/partials/ui/sparkline.ejs", "sparkline"),
    ("admin/partials/ui/loading-skeleton.ejs", "loading-skeleton"),
    ("admin/partials/ui/tabs.ejs", "tabs"),
    ("admin/partials/ui/error-state.ejs", "error-state"),
    ("partials/captcha-field.ejs", "captcha-field"),
    ("maintenance.ejs", "maintenance"),
    ("admin/partials/ui/button.ejs", "button"),
    ("admin/partials/ui/page-header.ejs", "page-header"),
    ("profile/modals/feedback.ejs", "feedback"),
    ("profile/modals/app-download.ejs", "app-download"),
    ("partials/home-shortcuts.ejs", "home-shortcuts"),
    ("partials/app-steps.ejs", "app-steps"),
    ("partials/home-shortcut-css.ejs", "home-shortcut-css"),
    ("partials/reward-fab.ejs", "reward-fab"),
    ("admin/partials/agent-subnav.ejs", "agent-subnav"),
    ("partials/home-game-card.ejs", "home-game-card"),
    ("profile/modals/claim-center.ejs", "claim-center"),
    ("profile/modals/security-devices.ejs", "security-devices"),
    ("profile/modals/badges.ejs", "badges"),
    ("profile/modals/security-password.ejs", "security-password"),
    ("profile/modals/login-history.ejs", "login-history"),
    ("profile/modals/security-personal.ejs", "security-personal"),
    ("profile/modals/security-pin-create.ejs", "security-pin-create"),
    ("partials/vip-scratch-cards.ejs", "vip-scratch-cards"),
    ("profile/modals/transactions.ejs", "transactions"),
    ("admin/partials/account-menu.ejs", "account-menu"),
    ("profile/modals/share.ejs", "share"),
    ("logout-confirm.ejs", "logout-confirm"),
    ("errors/csrf.ejs", "csrf"),
    ("profile/modals/support.ejs", "support"),
    ("admin/partials/bottom-nav.ejs", "admin-bottom-nav"),
    ("error.ejs", "error"),
    ("profile/modals/security-card-add.ejs", "security-card-add"),
    ("profile/modals/security-pin-reset.ejs", "security-pin-reset"),
    ("profile/modals/security-pin-change.ejs", "security-pin-change"),
    ("admin/partials/ui/modal.ejs", "modal"),
    ("profile/modals/stats.ejs", "stats"),
    ("profile/modals/history.ejs", "history"),
    ("profile/modals/streak.ejs", "streak"),
    ("admin/partials/ui/pagination.ejs", "pagination"),
    ("profile/modals/responsible.ejs", "responsible"),
    ("agent/partials-statement.ejs", "agent-statement"),
    ("admin/partials/ui/filter-bar.ejs", "filter-bar"),
    ("profile/modals/vip.ejs", "vip"),
    ("partials/home-hub-css.ejs", "home-hub-css"),
    ("admin/partials/ui/form-field.ejs", "form-field"),
    ("profile/modals/loyalty.ejs", "loyalty"),
    ("admin/partials/sms-health.ejs", "sms-health"),
    ("partials/home-features.ejs", "home-features"),
    ("profile/modals/cards.ejs", "cards"),
    ("admin/partials/load-error.ejs", "load-error"),
    ("admin/partials/ui/kpi-card.ejs", "kpi-card"),
    ("admin/partials/auth-shell.ejs", "auth-shell"),
    ("admin/partials/topbar.ejs", "topbar"),
    ("admin/logout-confirm.ejs", "admin-logout-confirm"),
    ("admin/2fa-confirm.ejs", "admin-2fa-confirm"),
    ("admin/2fa-backup-codes.ejs", "admin-2fa-backup-codes"),
    ("agent/login.ejs", "agent-login"),
    ("agent/2fa.ejs", "agent-2fa"),
    ("agent/user-login.ejs", "agent-user-login"),
    ("partials/head.ejs", "head"),
    ("partials/bottom-nav.ejs", "bottom-nav"),
    ("games/launch-go.ejs", "games-launch-go"),
    ("games/launch-confirm.ejs", "games-launch-confirm"),
    ("profile/claim-center.ejs", "profile-claim-center"),
    ("admin/partials/admin-layout.ejs", "admin-layout"),
    ("admin/partials/sidebar.ejs", "admin-sidebar"),
    ("admin/telegram-link.ejs", "admin-telegram-link"),
    ("admin/legacy-admins.ejs", "admin-legacy-admins"),
    ("admin/cron-job-logs.ejs", "admin-cron-job-logs"),
    ("admin/user-roles.ejs", "admin-user-roles"),
    ("admin/2fa-verify.ejs", "admin-2fa-verify"),
    ("partials/navbar.ejs", "navbar"),
    ("rules.ejs", "rules"),
    ("privacy.ejs", "privacy"),
    ("terms.ejs", "terms"),
    ("app/update.ejs", "app-update"),
    ("reset-password.ejs", "reset-password"),
    ("extra/faq.ejs", "extra-faq"),
    ("tickets/index.ejs", "tickets-index"),
    ("profile/feedback.ejs", "profile-feedback-page"),
    ("admin/role-edit.ejs", "admin-role-edit"),
    ("profile/app-download.ejs", "profile-app-download-page"),
    ("news-detail.ejs", "news-detail"),
    ("admin/activity.ejs", "admin-activity"),
    ("admin/news.ejs", "admin-news"),
    ("admin/promotions.ejs", "admin-promotions"),
    ("admin/withdrawal-window.ejs", "admin-withdrawal-window"),
    ("admin/vip-history.ejs", "admin-vip-history"),
    ("admin/queues.ejs", "admin-queues"),
    ("admin/bonuses.ejs", "admin-bonuses"),
    ("admin/login.ejs", "admin-login"),
    ("admin/2fa-setup.ejs", "admin-2fa-setup"),
    ("forgot-password.ejs", "forgot-password"),
    ("tickets/my-tickets.ejs", "tickets-my-tickets"),
    ("games/play.ejs", "games-play"),
    ("partials/reset-support.ejs", "reset-support"),
    ("reset-password-code.ejs", "reset-password-code"),
    ("partials/lobby-banner.ejs", "lobby-banner"),
    ("partials/home-popups.ejs", "home-popups"),
    ("profile/transactions.ejs", "profile-transactions"),
    ("tickets/checkout.ejs", "tickets-checkout"),
    ("tickets/event.ejs", "tickets-event"),
    ("agent/account.ejs", "agent-account"),
    ("admin/tournaments.ejs", "admin-tournaments"),
    ("admin/stuck-rounds.ejs", "admin-stuck-rounds"),
    ("admin/reports.ejs", "admin-reports"),
    ("admin/bot-ip-rules.ejs", "admin-bot-ip-rules"),
    ("admin/roles-matrix.ejs", "admin-roles-matrix"),
    ("admin/notifications.ejs", "admin-notifications"),
    ("admin/roles.ejs", "admin-roles"),
    ("admin/support.ejs", "admin-support"),
    ("admin/partials/ui/data-table.ejs", "data-table"),
    ("admin/transactions.ejs", "admin-transactions"),
    ("admin/bets.ejs", "admin-bets"),
    ("admin/users.ejs", "admin-users"),
    ("payment/summary.ejs", "payment-summary"),
    ("admin/user-detail.ejs", "admin-user-detail"),
    ("admin/gameProviders.ejs", "admin-game-providers"),
    ("admin/login-history.ejs", "admin-login-history"),
    ("admin/sentry-status.ejs", "admin-sentry-status"),
    ("admin/bot-monitoring.ejs", "admin-bot-monitoring"),
    ("admin/cache.ejs", "admin-cache"),
    ("admin/api-keys.ejs", "admin-api-keys"),
    ("admin/notification-templates.ejs", "admin-notification-templates"),
    ("admin/queue-dlq.ejs", "admin-queue-dlq"),
    ("accumulator.ejs", "accumulator"),
    ("my-bets.ejs", "my-bets"),
    ("partials/announcements.ejs", "partials-announcements"),
    ("partials/floating-promo.ejs", "partials-floating-promo"),
    ("partials/footer.ejs", "partials-footer"),
    ("partials/header.ejs", "partials-header"),
    ("partials/sidebar.ejs", "partials-sidebar"),
    ("partials/tournament-showcase.ejs", "partials-tournament-showcase"),
    ("profile/share.ejs", "profile-share"),
    ("profile/streak.ejs", "profile-streak"),
    ("profile/wheel.ejs", "profile-wheel"),
    ("promotions.ejs", "promotions"),
    ("agent/partials-shell.ejs", "agent-partials-shell"),
    ("agent/user.ejs", "agent-user"),
    ("admin/announcements.ejs", "admin-announcements"),
    ("admin/gameProviderSetup.ejs", "admin-game-provider-setup"),
    ("admin/payment-methods.ejs", "admin-payment-methods"),
    ("admin/queue-jobs.ejs", "admin-queue-jobs"),
    ("coins.ejs", "coins"),
    ("extra/invitation.ejs", "extra-invitation"),
    ("index.ejs", "index"),
    ("profile.ejs", "profile"),
    ("profile/history.ejs", "profile-history"),
    ("registration.ejs", "registration"),
    ("payment/admin.ejs", "payment-admin"),
    ("payment/deposits.ejs", "payment-deposits"),
    ("payment/history.ejs", "payment-history"),
    ("admin/games.ejs", "admin-games"),
    ("admin/notification-template-form.ejs", "admin-notification-template-form"),
    ("admin/referrals.ejs", "admin-referrals"),
    ("admin/settings.ejs", "admin-settings"),
    ("admin/backups.ejs", "admin-backups"),
    ("admin/cron-jobs.ejs", "admin-cron-jobs"),
    ("admin/duplicate-accounts.ejs", "admin-duplicate-accounts"),
    ("admin/fraud-logs.ejs", "admin-fraud-logs"),
    ("admin/integrations.ejs", "admin-integrations"),
    ("admin/matches.ejs", "admin-matches"),
    ("admin/system-settings.ejs", "admin-system-settings"),
    ("agent/panel.ejs", "agent-panel"),
    ("payment/wallet.ejs", "payment-wallet"),
    ("extra/promotion.ejs", "extra-promotion"),
    ("profile/modals/referral.ejs", "profile-modals-referral"),
    ("profile/security.ejs", "profile-security"),
    ("tournaments.ejs", "tournaments"),
    ("games/lobby.ejs", "games-lobby"),
    ("matches.ejs", "matches"),
    ("notifications.ejs", "notifications"),
    ("profile/badges.ejs", "profile-badges"),
    ("profile/cards.ejs", "profile-cards"),
    ("profile/contest.ejs", "profile-contest"),
    ("profile/periodic.ejs", "profile-periodic"),
    ("profile/rewards.ejs", "profile-rewards"),
    ("profile/vip.ejs", "profile-vip"),
    ("admin/agent-detail.ejs", "admin-agent-detail"),
    ("admin/analytics.ejs", "admin-analytics"),
    ("admin/bot-logs.ejs", "admin-bot-logs"),
    ("admin/deposits.ejs", "admin-deposits"),
    ("admin/popups.ejs", "admin-popups"),
    ("admin/audit-logs.ejs", "admin-audit-logs"),
    ("admin/fraud-monitoring.ejs", "admin-fraud-monitoring"),
    ("admin/password-resets.ejs", "admin-password-resets"),
    ("admin/security-overview.ejs", "admin-security-overview"),
    ("admin/system-diagnostics.ejs", "admin-system-diagnostics"),
    ("admin/telegram.ejs", "admin-telegram"),
    ("admin/withdrawals.ejs", "admin-withdrawals"),
    ("admin/sms-deposit.ejs", "admin-sms-deposit"),
    ("payment/admin-payment-methods.ejs", "payment-admin-payment-methods"),
    ("login.ejs", "login"),
    ("profile/support.ejs", "profile-support"),
    ("profile/referral.ejs", "profile-referral"),
    ("sports/index.ejs", "sports-index"),
    ("match-detail.ejs", "match-detail"),
    ("payment/withdraw.ejs", "payment-withdraw"),
    ("profile/cashback.ejs", "profile-cashback"),
    ("profile/freebet.ejs", "profile-freebet"),
    ("profile/index.ejs", "profile-index"),
    ("profile/responsible.ejs", "profile-responsible"),
    ("help-center.ejs", "help-center"),
    ("news.ejs", "news"),
    ("predictions.ejs", "predictions"),
    ("admin/contest-payouts.ejs", "admin-contest-payouts"),
    ("admin/localization.ejs", "admin-localization"),
    ("admin/security-status.ejs", "admin-security-status"),
    ("admin/diagnostics.ejs", "admin-diagnostics"),
    ("admin/tickets.ejs", "admin-tickets"),
    ("admin/markets.ejs", "admin-markets"),
    ("admin/dashboard.ejs", "admin-dashboard"),
    ("leaderboard.ejs", "leaderboard"),
    ("tournament-detail.ejs", "tournament-detail"),
    ("profile/chat.ejs", "profile-chat"),
    ("profile/login-history.ejs", "profile-login-history"),
    ("profile/loyalty.ejs", "profile-loyalty"),
    ("profile/missions.ejs", "profile-missions"),
    ("payment/deposit.ejs", "payment-deposit"),
    ("admin/agents.ejs", "admin-agents"),
    ("admin/api-logs.ejs", "admin-api-logs"),
    ("admin/chat.ejs", "admin-chat"),
    ("admin/feature-flags.ejs", "admin-feature-flags"),
    ("admin/leaderboard.ejs", "admin-leaderboard"),
    ("admin/logs.ejs", "admin-logs"),
    ("admin/vip.ejs", "admin-vip"),
];


pub fn name_for_path(path: &str) -> Option<&'static str> {
    CONVERTED.iter().find(|(p, _)| path.ends_with(&format!("/views/{p}"))).map(|(_, n)| *n)
}
pub fn shim(name: &str) -> String {
    // admin-layout-এর adminResolve/adminPalette ফাংশন JSON-এ যায় না; যেসব পেজের লাগে শুধু তাদের জন্য এখানে হিসাব করে পাঠানো হয়
    let extra = match name {
        "admin-layout" => ", __palette: locals.part === 'close' ? null : (typeof adminPalette === 'function' ? adminPalette() : null), __resolved: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-telegram-link" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('telegram') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-legacy-admins" | "admin-user-roles" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('user-roles') : null",
        "admin-cron-job-logs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('cron-jobs') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-role-edit" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('roles') : null",
        "admin-activity" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('activity') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-news" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('news') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-promotions" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('promotions') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-withdrawal-window" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('withdrawal-window') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-vip-history" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('vip') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-queues" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('queues') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-bonuses" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('bonuses') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-tournaments" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('tournaments') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-stuck-rounds" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('stuck-rounds') : null",
        "admin-reports" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('reports') : null",
        "admin-bot-ip-rules" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('bot-monitoring') : null",
        "admin-roles-matrix" | "admin-roles" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('roles') : null",
        "admin-notifications" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('notifications') : null",
        "admin-support" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('support') : null",
        "admin-transactions" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('transactions') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-bets" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('bets') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-users" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('users') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null, __can: {users_ban: typeof adminCan === 'function' ? adminCan('users_ban') : true}",
        "payment-summary" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('summary') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-user-detail" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('users') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null, __can: {users_edit: typeof adminCan === 'function' ? adminCan('users_edit') : true, bot_monitoring_manage: typeof adminCan === 'function' ? adminCan('bot_monitoring_manage') : true, settings_edit: typeof adminCan === 'function' ? adminCan('settings_edit') : true, users_view: typeof adminCan === 'function' ? adminCan('users_view') : true, security_reset: typeof adminCan === 'function' ? adminCan('security_reset') : true, users_ban: typeof adminCan === 'function' ? adminCan('users_ban') : true, users_delete: typeof adminCan === 'function' ? adminCan('users_delete') : true}",
        "admin-game-providers" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('providers') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null, __can: {games_manage: typeof adminCan === 'function' ? adminCan('games_manage') : true, settings_edit: typeof adminCan === 'function' ? adminCan('settings_edit') : true}",
        "admin-login-history" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('login-history') : null",
        "admin-sentry-status" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('sentry-status') : null",
        "admin-bot-monitoring" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('bot-monitoring') : null",
        "admin-cache" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('cache') : null",
        "admin-api-keys" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('api-keys') : null",
        "admin-notification-templates" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('notification-templates') : null",
        "admin-queue-dlq" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('queue-jobs') : null",
        "admin-announcements" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('announcements') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-game-provider-setup" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('games') : null",
        "admin-payment-methods" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('payment-methods') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-queue-jobs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('queue-jobs') : null",
        "payment-admin" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve(locals.tab === 'withdraw' ? 'payments-withdraw' : 'payments') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null, __can: {reports_view: typeof adminCan === 'function' ? adminCan('reports_view') : true, payments_approve: typeof adminCan === 'function' ? adminCan('payments_approve') : true, payments_reject: typeof adminCan === 'function' ? adminCan('payments_reject') : true}",
        "payment-deposits" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('deposits') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-games" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('games') : null",
        "admin-notification-template-form" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('notification-templates') : null",
        "admin-referrals" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('referrals') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-settings" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('settings') : null",
        "admin-backups" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('backups') : null",
        "admin-cron-jobs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('cron-jobs') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-duplicate-accounts" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('duplicate-accounts') : null",
        "admin-fraud-logs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('fraud-logs') : null",
        "admin-integrations" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('integrations') : null",
        "admin-matches" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('matches') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-system-settings" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('system-settings') : null",
        "admin-agent-detail" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('agents') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-analytics" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('analytics') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-bot-logs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('bot-logs') : null",
        "admin-deposits" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('deposits') : null",
        "admin-popups" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('popups') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-audit-logs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('audit-logs') : null",
        "admin-fraud-monitoring" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('fraud-monitoring') : null",
        "admin-password-resets" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('password-resets') : null",
        "admin-security-overview" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('security-overview') : null",
        "admin-system-diagnostics" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('system-diagnostics') : null",
        "admin-telegram" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('telegram') : null",
        "admin-withdrawals" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('withdrawals') : null",
        "admin-sms-deposit" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('sms-deposit') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "payment-admin-payment-methods" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('payment-methods') : null",
        "admin-contest-payouts" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('leaderboard') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-localization" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('localization') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-security-status" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('security-status') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-diagnostics" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('diagnostics') : null",
        "admin-tickets" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('tickets') : null",
        "admin-markets" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('matches') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-dashboard" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('dashboard') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null, __can: {payments_view: typeof adminCan === 'function' ? adminCan('payments_view') : true, support_view: typeof adminCan === 'function' ? adminCan('support_view') : true, games_manage: typeof adminCan === 'function' ? adminCan('games_manage') : true, bot_monitoring_manage: typeof adminCan === 'function' ? adminCan('bot_monitoring_manage') : true, reports_view: typeof adminCan === 'function' ? adminCan('reports_view') : true, users_view: typeof adminCan === 'function' ? adminCan('users_view') : true, system_diagnostics_view: typeof adminCan === 'function' ? adminCan('system_diagnostics_view') : true, backups_manage: typeof adminCan === 'function' ? adminCan('backups_manage') : true}",
        "admin-agents" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('agents') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-api-logs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('api-logs') : null",
        "admin-chat" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('chat') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-feature-flags" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('features') : null",
        "admin-leaderboard" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('leaderboard') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-logs" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('logs') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        "admin-vip" => ", __palette: typeof adminPalette === 'function' ? adminPalette() : null, __resolved: typeof adminResolve === 'function' ? adminResolve('vip') : null, __resolvedClose: typeof adminResolve === 'function' ? adminResolve(locals.active) : null",
        _ => "",
    };
    format!("<%- __partial({name:?}, JSON.stringify(Object.assign({{}}, locals, {{__canHealth: typeof adminCan === 'function' ? adminCan('system_diagnostics_view') : true{extra}}})), locals.lang || 'bn', typeof __STAMP !== 'undefined' ? __STAMP : '') %>")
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

fn locale(root: &Path, lang: &str, stamp: &str) -> Value {
    static CACHE: OnceLock<Mutex<HashMap<String, Value>>> = OnceLock::new();
    let key = format!("{lang}:{stamp}");
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(v) = cache.lock().unwrap().get(&key) { return v.clone(); }
    let v = std::fs::read_to_string(root.join("locales").join(format!("{lang}.json")))
        .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_else(|| json!({}));
    cache.lock().unwrap().insert(key, v.clone());
    v
}

pub fn render(root: &Path, name: &str, locals_json: &str, lang: &str, stamp: &str) -> String {
    let l: Value = serde_json::from_str(locals_json).unwrap_or_else(|_| json!({}));
    let table = locale(root, lang, stamp);
    // page.js-এর t: লেখা না থাকলে বা ফাঁকা হলে নামটাই
    let t = |k: &str| table.get(k).and_then(Value::as_str).filter(|v| !v.is_empty()).unwrap_or(k).to_string();
    let te = |k: &str| esc(&json!(t(k)));
    match name {
        "flash" => {
            let mut out = String::new();
            for (key, cls, mark) in [("success", "alert-success", "✅"), ("error", "alert-error", "❌")] {
                let v = get(&l, key);
                if truthy(v) {
                    if let Some(a) = v.as_array() {
                        if !a.is_empty() { out += &format!("\n  <div class=\"alert {cls}\">{mark} {}</div>\n", esc(&a[0])); }
                    }
                }
                out += "\n";
            }
            // শেষ tag-এর পরের newline: template-এ দুই block-এর মাঝে ও শেষে একটি করে
            out
        }
        "agent-flash" => {
            let mut out = String::new();
            for (key, cls, role) in [("success", "ui-alert--success", "status"), ("error", "ui-alert--danger", "alert")] {
                if let Some(a) = get(&l, key).as_array() {
                    for m in a { out += &format!("<div class=\"ui-alert {cls}\" role=\"{role}\"><span>{}</span></div>", esc(m)); }
                }
                out += "\n";
            }
            out
        }
        "sms-2fa" => format!("<label class=\"ui-field\"><span class=\"ui-label\">{}</span>\n  <input type=\"text\" name=\"twofa_code\" class=\"ui-input pm-2fa-input\" data-pm-2fa-input inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" placeholder=\"{}\"></label>\n",
            te("admin_2fa_stepup_label"), te("admin_2fa_stepup_placeholder")),
        "status-dot" => format!("<span class=\"ui-dot ui-dot--{}\">{}</span>\n",
            esc(&json!(or(get(&l, "dotState"), "unknown"))), esc(&json!(or(get(&l, "dotLabel"), "")))),
        "money" => {
            let size = if get(&l, "moneySize").as_str() == Some("lg") { "ui-money--lg" } else { "" };
            let html = crate::admin_ui::call(&json!({"op":"moneyHtml","args":[get(&l,"moneyAmount"), get(&l,"moneyDir"), size]}));
            format!("{}\n", html.as_str().unwrap_or(""))
        }
        "trx" => {
            let v = get(&l, "trxValue");
            if truthy(v) {
                format!("<button type=\"button\" class=\"ui-trx\" data-copy=\"{0}\" aria-label=\"{1}: {0}\"><span>{0}</span><i class=\"far fa-copy\" aria-hidden=\"true\"></i></button>\n", esc(v), te("aui_copy_trx"))
            } else { "<span class=\"u-text-2\">—</span>\n".into() }
        }
        "empty-state" => {
            let tone = get(&l, "emptyTone");
            let mut out = format!("<div class=\"ui-empty{}\">\n  <span class=\"ui-empty__icon\" aria-hidden=\"true\"><i class=\"fas {}\"></i></span>\n  <p class=\"ui-empty__title\">{}</p>\n  ",
                if truthy(tone) { format!(" ui-empty--{}", text(tone)) } else { String::new() },
                esc(&json!(or(get(&l, "emptyIcon"), "fa-inbox"))),
                esc(&json!(or(get(&l, "emptyTitle"), &t("aui_empty_title")))));
            if get(&l, "emptyText") != &json!(false) {
                out += &format!("<p class=\"ui-empty__text\">{}</p>", esc(&json!(or(get(&l, "emptyText"), &t("aui_empty_text")))));
            }
            out + "\n</div>\n"
        }
        "badge" => {
            let tone = if truthy(get(&l, "badgeTone")) { text(get(&l, "badgeTone")) }
                else { crate::admin_ui::call(&json!({"op":"toneFor","args":[get(&l,"badgeStatus")]})).as_str().unwrap_or("neutral").into() };
            let label = get(&l, "badgeLabel");
            let text_v = if !label.is_null() { text(label) } else {
                let key = crate::admin_ui::call(&json!({"op":"statusLabelKey","args":[get(&l,"badgeStatus")]}));
                match key.as_str() {
                    Some(k) => { let v = t(k); if v != k { v } else { status_fallback(get(&l, "badgeStatus")) } }
                    None => status_fallback(get(&l, "badgeStatus")),
                }
            };
            let size = get(&l, "badgeSize");
            let icon = get(&l, "badgeIcon");
            format!("<span class=\"ui-badge ui-badge--{}{}\">{}<span>{}</span></span>\n", esc(&json!(tone)),
                if truthy(size) { format!(" ui-badge--{}", text(size)) } else { String::new() },
                if truthy(icon) { format!("<i class=\"fas {}\" aria-hidden=\"true\"></i>", esc(icon)) }
                else { "<span class=\"ui-badge__dot\" aria-hidden=\"true\"></span>".into() },
                esc(&json!(text_v)))
        }
        "card" => {
            let mut out = format!("<section class=\"ui-card{}\">\n", if truthy(get(&l, "cardHero")) { " ui-card--hero" } else { "" });
            if truthy(get(&l, "cardTitle")) {
                out += "  <div class=\"ui-card__head\">\n    <div><h2 class=\"ui-card__title\">";
                if truthy(get(&l, "cardIcon")) { out += &format!("<i class=\"fas {}\" aria-hidden=\"true\"></i>", esc(get(&l, "cardIcon"))); }
                out += &format!("<span>{}</span></h2>", esc(get(&l, "cardTitle")));
                if truthy(get(&l, "cardSub")) { out += &format!("<p class=\"ui-card__sub\">{}</p>", esc(get(&l, "cardSub"))); }
                out += "</div>\n";
                if truthy(get(&l, "cardActionsHtml")) { out += &format!("    <div class=\"u-row\">{}</div>\n", text(get(&l, "cardActionsHtml"))); }
                out += "  </div>\n";
            }
            out += &format!("  <div class=\"{}\">{}</div>\n</section>\n",
                if truthy(get(&l, "cardFlush")) { "u-mt-4" } else { "ui-card__body" }, or(get(&l, "cardBody"), ""));
            out
        }
        "reward-modal-assets" => {
            if truthy(get(&l, "isAgentUser")) { return String::new(); }
            let rm = if truthy(get(&l, "rmLabels")) { get(&l, "rmLabels").clone() } else { json!({}) };
            let safe = crate::admin_ui::call(&json!({"op":"jsonScriptSafe","args":[rm]}));
            format!("<link rel=\"stylesheet\" href=\"/css/reward-modal.css\">\n\n<script type=\"application/json\" id=\"rm-labels\">{}</script>\n<script src=\"/js/reward-modal.js\"></script>\n<script src=\"/js/reward-flows2.js\"></script>\n\n",
                safe.as_str().unwrap_or(""))
        }
        "profile-modal-assets" => {
            let labels = json!({"close":t("rm_close"),"loading":t("rm_loading"),"error":t("rm_error"),"filterBad":t("filter_warning"),"done":t("successful")});
            let safe = crate::admin_ui::call(&json!({"op":"jsonScriptSafe","args":[labels]}));
            format!("\n<link rel=\"stylesheet\" href=\"/css/profile-modal.css\">\n<link rel=\"stylesheet\" href=\"/css/vip-scratch.css\">\n<script type=\"application/json\" id=\"pm-labels\">{}</script>\n<script src=\"/js/content-filter.js\"></script>\n<script src=\"/js/profile-modal.js\"></script>\n<script src=\"/js/vip-scratch.js\"></script>\n",
                safe.as_str().unwrap_or(""))
        }

        "sparkline" => {
            let sp = crate::admin_ui::call(&json!({"op":"sparkPaths","args":[get(&l,"sparkPoints"),120,36]}));
            if sp.is_null() { return String::new(); }
            format!("<svg class=\"ui-spark{}\" viewBox=\"0 0 {} {}\" preserveAspectRatio=\"none\" role=\"img\" aria-label=\"{}\"><path class=\"ui-spark__area\" d=\"{}\"/><path class=\"ui-spark__line\" d=\"{}\"/></svg>\n",
                if get(&l,"sparkTrend").as_str()==Some("auto") { format!(" ui-spark--{}", text(&sp["trend"])) } else { String::new() },
                text(&sp["width"]), text(&sp["height"]),
                esc(&json!(or(get(&l,"sparkLabel"), &t("aui_spark_7d")))), esc(&sp["area"]), esc(&sp["line"]))
        }
        "loading-skeleton" => {
            let n = if truthy(get(&l,"skelRows")) { get(&l,"skelRows").as_f64().unwrap_or(5.0) as i64 } else { 5 };
            let mut out = format!("<div class=\"ui-skel-rows\" role=\"status\" aria-live=\"polite\" aria-busy=\"true\">\n  <span class=\"sr-only\">{}</span>\n", te("aui_loading"));
            if get(&l,"skelVariant").as_str() == Some("kpi") {
                out += "    <span class=\"ui-skel ui-skel--line ui-skel--w-50\"></span>\n    <span class=\"ui-skel ui-skel--kpi\"></span>\n    <span class=\"ui-skel ui-skel--line ui-skel--w-30\"></span>\n";
            } else {
                for _ in 0..n.max(0) { out += "    <div class=\"ui-skel-row\"><span class=\"ui-skel ui-skel--line ui-skel--w-90\"></span><span class=\"ui-skel ui-skel--line ui-skel--w-70\"></span><span class=\"ui-skel ui-skel--line ui-skel--w-50\"></span></div>\n"; }
            }
            out + "</div>\n"
        }
        "tabs" => {
            let tabs = get(&l,"tabsList").as_array().cloned().unwrap_or_default();
            if tabs.len() <= 1 { return String::new(); }
            let mut out = format!("<nav class=\"ui-tabs\" aria-label=\"{}\">\n", esc(&json!(or(get(&l,"tabsLabel"), &t("aui_tabs_label")))));
            for tb in &tabs {
                out += &format!("    <a class=\"ui-tab{}\" href=\"{}\"{}>", if truthy(get(tb,"active")) {" is-active"} else {""}, esc(get(tb,"href")),
                    if truthy(get(tb,"active")) {" aria-current=\"page\""} else {""});
                if truthy(get(tb,"icon")) { out += &format!("<i class=\"fas {}\" aria-hidden=\"true\"></i>", esc(get(tb,"icon"))); }
                out += &format!("<span>{}</span>", esc(get(tb,"label")));
                if truthy(get(tb,"badge")) { out += &format!("<span class=\"adm-badge\" data-live-badge=\"{}\"></span>", esc(get(tb,"badge"))); }
                out += "</a>\n";
            }
            out + "  </nav>\n"
        }
        "error-state" => {
            let mut out = format!("<div class=\"ui-state-error\" role=\"alert\">\n  <i class=\"fas fa-triangle-exclamation ui-state-error__icon\" aria-hidden=\"true\"></i>\n  <div>\n    <p class=\"ui-state-error__title\">{}</p>\n    ",
                esc(&json!(or(get(&l,"errTitle"), &t("aui_error_title")))));
            if truthy(get(&l,"errHtml")) { out += &format!("<p class=\"ui-state-error__text\">{}</p>", text(get(&l,"errHtml"))); }
            else { out += &format!("<p class=\"ui-state-error__text\">{}</p>", esc(&json!(or(get(&l,"errText"), &t("aui_error_text"))))); }
            out += "\n    ";
            if truthy(get(&l,"errRetry")) { out += &format!("<button type=\"button\" class=\"ui-btn ui-btn--secondary ui-btn--sm\" data-ui-reload><i class=\"fas fa-rotate-right\" aria-hidden=\"true\"></i><span>{}</span></button>", te("aui_retry")); }
            out + "\n  </div>\n</div>\n"
        }
        "captcha-field" => {
            let c = get(&l,"captcha");
            if truthy(c) && truthy(get(c,"siteKey")) {
                format!("\n\n<div class=\"auth-field\">\n  <div class=\"cf-turnstile\" data-sitekey=\"{}\" data-action=\"{}\" data-size=\"flexible\" data-error-callback=\"livoCaptchaFailed\"></div>\n  <div id=\"captchaFailed\" role=\"alert\" hidden>\n    <p>{}</p>\n    <button type=\"button\" class=\"auth-link\" id=\"captchaRetry\">{}</button>\n  </div>\n</div>\n<script src=\"/js/captcha-status.js?v={}\"></script>\n<script src=\"https://challenges.cloudflare.com/turnstile/v0/api.js\" async defer></script>\n\n",
                    esc(get(c,"siteKey")), esc(get(c,"action")), te("error_captcha_unavailable"), te("captcha_retry"),
                    esc(&json!(or(get(&l,"assetVersion"), "dev"))))
            } else if truthy(c) {
                format!("\n\n<div class=\"auth-field\">\n  <label class=\"auth-label\" for=\"captcha_answer\">{} {}</label>\n  <input\n    type=\"text\"\n    id=\"captcha_answer\"\n    name=\"captcha_answer\"\n    class=\"auth-input\"\n    placeholder=\"{}\"\n    inputmode=\"numeric\"\n    autocomplete=\"off\"\n    required>\n</div>\n\n",
                    te("captcha_verify"), esc(get(c,"question")), te("captcha_answer_placeholder"))
            } else { "\n\n".into() }
        }
        "maintenance" => {
            let v = esc(&json!(or(get(&l,"assetVersion"), "dev")));
            format!("<!DOCTYPE html>\n<html lang=\"bn\">\n<head>\n <meta charset=\"UTF-8\">\n <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n <title>{} - {}</title>\n <link rel=\"stylesheet\" href=\"/css/fonts.css?v={v}\">\n <link rel=\"stylesheet\" href=\"/css/brand.css?v={v}\">\n <style nonce=\"{}\">\n   * {{ margin:0; padding:0; box-sizing:border-box; }}\n   body {{\n     background:#0a0a14;\n     color:#e8e8f0;\n     font-family:'Hind Siliguri',sans-serif;\n     display:flex; align-items:center; justify-content:center;\n     min-height:100vh; padding:20px;\n   }}\n   .box {{\n     background:#12121f;\n     border:1px solid #1e1e35;\n     border-radius:16px;\n     padding:40px 30px;\n     text-align:center;\n     max-width:380px;\n     width:100%;\n   }}\n   .icon {{ font-size:60px; margin-bottom:16px; }}\n   h1 {{ color:#f5c518; font-size:22px; margin-bottom:12px; }}\n   p {{ color:#aaa; font-size:14px; line-height:1.6; }}\n </style>\n</head>\n<body>\n  <div class=\"box\">\n    <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--page\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"{}\" decoding=\"async\"></picture>\n   <div class=\"icon\">🛠️</div>\n    <h1>{}</h1>\n    <p>{}</p>\n  </div>\n</body>\n</html>\n",
                te("mnt_title"), esc(get(&l,"siteName")), esc(get(&l,"cspNonce")), esc(get(&l,"siteName")), te("mnt_heading"), te("mnt_desc"))
        }
        "button" => button(&l),
        "page-header" => {
            let mut out = format!("<header class=\"ui-page-head\">\n  <div class=\"ui-page-head__text\">\n    <h1 class=\"ui-page-head__title\">{}</h1>\n    ", esc(get(&l,"phTitle")));
            if truthy(get(&l,"phSubtitle")) { out += &format!("<p class=\"ui-page-head__sub\">{}</p>", esc(get(&l,"phSubtitle"))); }
            out += "\n  </div>\n  ";
            let actions = get(&l,"phActions").as_array().cloned().unwrap_or_default();
            if !actions.is_empty() || truthy(get(&l,"phActionsHtml")) {
                out += "  <div class=\"ui-page-head__actions\">\n    ";
                for a in &actions {
                    let mut merged = json!({"btnLabel":null,"btnVariant":null,"btnSize":null,"btnIcon":null,"btnHref":null,"btnType":null,"btnAria":null,"btnBlock":null,"btnDisabled":null,"btnAttrs":null,"btnClass":null});
                    if let (Some(m), Some(o)) = (merged.as_object_mut(), a.as_object()) { for (k,v) in o { m.insert(k.clone(), v.clone()); } }
                    out += &button(&merged);
                }
                out += &format!("\n    {}\n  </div>\n  ", or(get(&l,"phActionsHtml"), ""));
            }
            out + "</header>\n"
        }

        "feedback" => format!("<div class=\"pm-frag\" data-pm-title=\"💬 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form\" action=\"/profile/feedback\" method=\"POST\" data-pm-form data-pm-reset>\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <label class=\"pm-label\" for=\"pmFbMsg\">{}</label>\n    <textarea class=\"pm-input\" id=\"pmFbMsg\" name=\"message\" required rows=\"6\" placeholder=\"{}\" data-pm-filter></textarea>\n    <button class=\"pm-btn pm-btn-gold pm-wide\" type=\"submit\">{}</button>\n  </form>\n</div>\n",
            te("fb_page_title"), esc(&json!(or(get(&l,"csrfToken"), ""))), te("fb_label"), te("fb_placeholder"), te("prof_deposit")),
        "app-download" => {
            let mut out = format!("<div class=\"pm-frag\" data-pm-title=\"📱 {}\">\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">📲</div>\n    <div class=\"pm-hero-lbl\">{}</div>\n    <div class=\"pm-hero-sub\">{}</div>\n  </div>\n  ",
                te("app_title"), te("app_name"), te("app_desc"));
            if truthy(get(&l,"release")) {
                out += &format!("\n  <a class=\"pm-btn\" href=\"/app/bet420.apk?v={}\" download>📥 {}</a>\n  <p class=\"pm-foot\"><a href=\"/app/update\">{}</a></p>\n  ",
                    esc(get(get(&l,"release"),"version")), te("app_download_android"), te("app_help"));
            } else {
                out += &format!("\n  <div class=\"pm-btn pm-btn-off\" aria-disabled=\"true\">📥 {}</div>\n  <p class=\"pm-foot\">{}</p>\n  ",
                    te("app_download_android"), te("app_coming_soon"));
            }
            out + "\n</div>\n"
        }
        "home-shortcuts" => {
            let mut out = "<div class=\"shortcut-bar\">\n".to_string();
            for (href, icon, key) in [("/payment/deposit","fa-wallet","deposit"),("/payment/withdraw","fa-hand-holding-dollar","withdrawal"),("/profile/rewards","fa-trophy","reward"),("/profile/cashback","fa-coins","rebate")] {
                out += &format!("  <a href=\"{href}\" class=\"shortcut-item\">\n    <div class=\"shortcut-icon-wrapper\">\n      <i class=\"fas {icon}\"></i>\n    </div>\n    <div class=\"shortcut-label\">{}</div>\n  </a>\n", te(key));
            }
            out + "</div>\n\n"
        }
        "app-steps" => format!("\n<h2 class=\"aps-h\"><i class=\"fab fa-android\" aria-hidden=\"true\"></i> {}</h2>\n<ol class=\"aps-l\"><li>{}</li><li>{}</li><li>{}</li></ol>\n<h2 class=\"aps-h\" id=\"iphone\"><i class=\"fab fa-apple\" aria-hidden=\"true\"></i> {}</h2>\n<ol class=\"aps-l\"><li>{}</li><li>{}</li><li>{}</li></ol>\n<style nonce=\"{}\">\n  .aps-h {{ font-size: 15px; font-weight: 700; color: var(--text-main); margin: 22px 0 8px; text-align: left; }}\n  .aps-l {{ margin: 0; padding-left: 20px; list-style: decimal; text-align: left; font-size: 13.5px; line-height: 1.7; color: var(--text-muted); }}\n</style>\n",
            te("app_android_title"), te("app_android_1"), te("app_android_2"), te("app_android_3"),
            te("app_ios_title"), te("app_ios_1"), te("app_ios_2"), te("app_ios_3"), esc(get(&l,"cspNonce"))),
        "home-shortcut-css" => SHORTCUT_CSS.into(),
        "reward-fab" => {
            if truthy(get(&l,"isAgentUser")) { return String::new(); }
            format!("\n\n<button type=\"button\" class=\"rm-fab\" data-reward-modal=\"treasure\"{} aria-label=\"{}\"><svg viewBox=\"0 0 120 100\" width=\"38\" height=\"32\" aria-hidden=\"true\"><path d=\"M12 48 Q12 14 60 14 Q108 14 108 48 Z\" fill=\"#d9822b\" stroke=\"#5a2e08\" stroke-width=\"5\"/><rect x=\"12\" y=\"46\" width=\"96\" height=\"42\" rx=\"6\" fill=\"#c0711f\" stroke=\"#5a2e08\" stroke-width=\"5\"/><rect x=\"12\" y=\"44\" width=\"96\" height=\"10\" fill=\"#ffd24a\"/><rect x=\"50\" y=\"42\" width=\"20\" height=\"24\" rx=\"4\" fill=\"#ffd24a\" stroke=\"#5a2e08\" stroke-width=\"4\"/></svg></button>\n\n",
                if truthy(get(&l,"user")) { "" } else { " data-login=\"1\"" }, te("rm_tb_title"))
        }
        "agent-subnav" => {
            let mut out = format!("<div class=\"adm-agnav\">\n  <nav class=\"adm-agnav__tabs\" aria-label=\"{}\">\n    \n      ", te("agent_admin_title"));
            for n in get(&l,"navItems").as_array().cloned().unwrap_or_default() {
                let on = get(&n,"v") == get(&l,"navActive");
                out += &format!("<a class=\"adm-agnav__link{}\" href=\"{}\"{}><i class=\"fas {}\" aria-hidden=\"true\"></i> {}</a>\n    \n      ",
                    if on {" is-active"} else {""}, esc(get(&n,"href")), if on {" aria-current=\"page\""} else {""},
                    esc(get(&n,"icon")), esc(get(&n,"label")));
            }
            out.truncate(out.len() - 6);
            out += "  </nav>\n  \n";
            if truthy(get(&l,"search")) {
                let q = get(&l,"search");
                out += &format!("  <form method=\"GET\" action=\"{}\" class=\"adm-agnav__search\" role=\"search\">\n    <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n    <input class=\"ui-input\" type=\"search\" name=\"q\" value=\"{}\" maxlength=\"30\" placeholder=\"{}\" aria-label=\"{}\" autocapitalize=\"none\" spellcheck=\"false\">\n    <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button>\n  </form>\n  \n",
                    esc(get(q,"action")), esc(&json!(or(get(q,"q"), ""))), esc(get(q,"placeholder")), esc(get(q,"placeholder")), te("agent_search_btn"));
            }
            out + "</div>\n"
        }
        "home-game-card" => {
            let g = get(&l,"g");
            let img = format!("<div class=\"art-box{}\"><img src=\"{}\" data-fallback=\"{}\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\" decoding=\"async\" width=\"160\" height=\"160\"><span class=\"art-name\" aria-hidden=\"true\">{}</span></div>",
                if truthy(get(g,"thumbnail_url")) { "" } else { " noimg" },
                esc(&json!(or(get(g,"thumbnail_url"), &text(get(g,"fallback_art"))))), esc(get(g,"fallback_art")), esc(get(g,"name")));
            if truthy(get(g,"suspended")) {
                format!("\n\n<div class=\"cs-card cs-suspended\" aria-disabled=\"true\" title=\"{}\">\n  {}\n  <div class=\"cs-meta\"><div class=\"cs-name\">{}</div><div class=\"cs-prov\"><strong>{}</strong></div></div>\n</div>\n\n",
                    te("auto_suspend_badge"), img, esc(get(g,"name")), te("auto_suspend_badge"))
            } else {
                format!("\n\n<a class=\"cs-card\" href=\"/games/launch/{}/{}\" aria-label=\"{}\">\n  {}\n  <div class=\"cs-meta\"><div class=\"cs-name\">{}</div></div>\n</a>\n\n",
                    esc(&json!(encode_uri(&text(get(g,"provider"))))), esc(&json!(encode_uri(&text(get(g,"provider_game_id"))))),
                    esc(get(g,"name")), img, esc(get(g,"name")))
            }
        }
        "claim-center" => {
            let mut out = format!("\n<div class=\"pm-frag\" data-pm-title=\"🎁 {}\">\n  <ul class=\"pm-list\">\n    ", te("cc_title"));
            for (key, ico, name, desc) in [("egg", "🥚", "cc_egg_name", "cc_egg_desc"), ("red", "🧧", "cc_red_name", "cc_red_desc"), ("wheel", "🎡", "cc_wheel_name", "cc_wheel_desc")] {
                out += &format!("\n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\">{ico}</span>\n      <span class=\"pm-item-main\">{}<small>{} {}</small></span>\n      <button type=\"button\" class=\"pm-btn pm-btn-gold\" data-reward-modal=\"{key}\">{}</button>\n    </li>\n    ",
                    te(name), te("cc_prize"), te(desc), te("cc_claim"));
            }
            out + "\n  </ul>\n</div>\n"
        }
        "security-devices" => format!("\n<div class=\"pm-frag\" data-pm-title=\"📱 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secdev\" action=\"/profile/devices/logout-all-others\" method=\"POST\" data-confirm=\"{}\" data-pm-form data-pm-reload=\"security-devices\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n  </form>\n</div>\n",
            te("logout_all_other_devices"), te("logout_all_confirm"), esc(&json!(or(get(&l, "csrfToken"), ""))), te("logout_all_other_devices")),
        "badges" => {
            let b = get(&l, "badges").as_array().cloned().unwrap_or_default();
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = format!("\n<div class=\"pm-frag\" data-pm-title=\"🏆 {}\">\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🏆</div>\n    <div class=\"pm-hero-num\">{} / {}</div>\n    <div class=\"pm-hero-sub\">{}</div>\n  </div>\n  <div class=\"pm-grid\">\n    ",
                te("bdg_title"), b.iter().filter(|x| truthy(get(x, "earned"))).count(), b.len(), te("bdg_earned"));
            for x in &b {
                let earned = truthy(get(x, "earned"));
                let name = if en && truthy(get(x, "code")) { te(&format!("bdg_n_{}", text(get(x, "code")))) } else { esc(get(x, "name")) };
                let desc = if en && truthy(get(x, "code")) { te(&format!("bdg_d_{}", text(get(x, "code")))) } else { esc(get(x, "desc")) };
                out += &format!("\n    <div class=\"pm-badge{}\">\n      <div class=\"pm-badge-ico{}\">{}</div>\n      <div class=\"pm-badge-nm\">{name}</div>\n      <div class=\"pm-badge-ds\">{desc}</div>\n      ",
                    if earned { " pm-on" } else { "" }, if earned { "" } else { " pm-gray" }, esc(get(x, "icon")));
                if earned {
                    out += &format!("<span class=\"pm-chip pm-chip-green\">✅ {} (+{})</span>\n      ", te("badge_earned"), esc(get(x, "reward")));
                } else {
                    out += &format!("<span class=\"pm-chip\">🔒 +{} {}</span>", esc(get(x, "reward")), te("taka"));
                }
                out += "\n    </div>\n    ";
            }
            out += &format!("\n  </div>\n  <p class=\"pm-foot\">{}<br>{}</p>\n</div>\n", te("bdg_info_1"), te("bdg_info_2"));
            out
        }
        "security-password" => format!("\n<div class=\"pm-frag\" data-pm-title=\"🔒 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secpass\" action=\"/profile/change-password\" method=\"POST\" data-pm-form data-pm-reload=\"security-password\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"currentPassword\" required>\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"newPassword\" required>\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"confirmPassword\" required>\n    </label>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n  </form>\n</div>\n",
            te("change_password_title"), esc(&json!(or(get(&l, "csrfToken"), ""))), te("current_password"), te("new_password"), te("confirm_new_password"), te("change_password_btn")),
        "login-history" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let logins = get(&l, "logins").as_array().cloned().unwrap_or_default();
            let mut out = format!("\n<div class=\"pm-frag\" data-pm-title=\"🔐 {}\">\n  ", te("login_history_title"));
            if !logins.is_empty() {
                out += "\n  <ul class=\"pm-list\">\n    ";
                for x in &logins {
                    let icon = match get(x, "deviceType").as_str() { Some("Mobile") => "fa-mobile-screen", Some("Tablet") => "fa-tablet-screen-button", _ => "fa-desktop" };
                    out += &format!("\n    <li class=\"pm-item\">\n      <span class=\"pm-item-main\">\n        <i class=\"fas {icon}\" aria-hidden=\"true\"></i>\n        {} · {}\n        <small>{}{}</small>\n        <small>{}</small>\n      </span>\n      ",
                        esc(get(x, "browser")), esc(get(x, "os")), esc(get(x, "ip")),
                        if truthy(get(x, "location")) { esc(&json!(format!(" · {}", text(get(x, "location"))))) } else { String::new() },
                        esc(&json!(locale_date(x.get("created_at"), en))));
                    if truthy(get(x, "is_new_device")) {
                        out += &format!("<span class=\"pm-chip pm-chip-gold\">{}</span>", te("new_device_badge"));
                    }
                    out += "\n    </li>\n    ";
                }
                out += "\n  </ul>\n  ";
            } else {
                out += &format!("<p class=\"pm-empty\">{}</p>", te("no_login_history"));
            }
            out += "\n  ";
            let page = get(&l, "page").as_f64().unwrap_or(1.0);
            if page > 1.0 || truthy(get(&l, "hasMore")) {
                out += "\n  <div class=\"pm-pager\">\n    ";
                if page > 1.0 {
                    out += &format!("<a class=\"pm-btn\" href=\"/profile/modal/login-history?page={}\" data-pm-nav>{}</a>", esc(&json!(page - 1.0)), te("back_to_page_prev"));
                }
                out += "\n    ";
                if truthy(get(&l, "hasMore")) {
                    out += &format!("<a class=\"pm-btn pm-btn-gold\" href=\"/profile/modal/login-history?page={}\" data-pm-nav>{}</a>", esc(&json!(page + 1.0)), te("back_to_page_next"));
                }
                out += "\n  </div>\n  ";
            }
            out + "\n</div>\n"
        }
        "security-personal" => {
            let u = get(&l, "user");
            format!("<div class=\"pm-frag\" data-pm-title=\"🪪 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-personal\" action=\"/profile/update-personal\" method=\"POST\" data-pm-form data-pm-reload=\"security-personal\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"text\" value=\"{}\" disabled>\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"email\" value=\"{}\" disabled>\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"text\" name=\"full_name\" value=\"{}\" placeholder=\"{}\" autocomplete=\"name\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"text\" name=\"phone\" value=\"{}\" placeholder=\"01XXXXXXXXX\" autocomplete=\"tel\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"current_password\" autocomplete=\"current-password\">\n    </label>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n  </form>\n</div>\n",
                te("sec_personal_info_title"), esc(&json!(or(get(&l, "csrfToken"), ""))),
                te("username_fixed"), esc(get(u, "username")), te("email"), esc(get(u, "email")),
                te("full_name"), esc(&json!(or(get(u, "full_name"), ""))), te("full_name_placeholder"),
                te("phone"), esc(&json!(or(get(u, "phone"), ""))), te("current_password"), te("update_info"))
        }
        "security-pin-create" => format!("\n<div class=\"pm-frag\" data-pm-title=\"🔐 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secpass\" action=\"/profile/withdraw-pin/create\" method=\"POST\" data-pm-form data-pm-reload=\"security-pin-create\" data-pin-submit>\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"pin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"confirmPin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <p class=\"pm-sub\">{}</p>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide pin-submit-btn\">{}</button>\n  </form>\n</div>\n",
            te("create_pin_btn"), esc(&json!(or(get(&l, "csrfToken"), ""))), te("new_pin"), te("confirm_new_pin"), te("pin_rules_hint"), te("create_pin_btn")),
        "vip-scratch-cards" => {
            let cards = get(&l, "cards").as_array().cloned().unwrap_or_default();
            if cards.is_empty() { return "\n\n\n".into(); }
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = format!("\n\n\n<section class=\"vsc-wrap\" aria-label=\"{}\"\n  data-vsc-hint=\"{}\" data-vsc-error=\"{}\" data-vsc-won=\"{}\">\n  <h3 class=\"vsc-title\">🎁 {}</h3>\n  <div class=\"vsc-list\">\n    ",
                te("vip_gift_cards"), te("vip_card_scratch_hint"), te("vip_card_error"), te("vip_card_won"), te("vip_gift_cards"));
            for c in &cards {
                let claimed = truthy(get(c, "claimed"));
                out += &format!("\n    <div class=\"vsc-card{}\" data-vsc-id=\"{}\">\n      <div class=\"vsc-prize\">\n        <span class=\"vsc-amt\">{}</span>\n        <small class=\"vsc-lbl\">VIP {} — {}</small>\n      </div>\n      ",
                    if claimed { " vsc-done" } else { "" }, esc(get(c, "id")),
                    if claimed { esc(&json!(format!("৳{}", locale_num(c.get("amount"), en)))) } else { String::new() },
                    if truthy(get(c, "level_name")) { esc(get(c, "level_name")) } else { esc(get(c, "to_level")) },
                    if claimed { te("vip_card_won") } else { te("upgrade_bonus") });
                if !claimed {
                    out += &format!("\n      <canvas class=\"vsc-cover\" aria-hidden=\"true\"></canvas>\n      <button type=\"button\" class=\"vsc-open\">{}</button>\n      ", te("vip_card_scratch_hint"));
                }
                out += "\n    </div>\n    ";
            }
            out + "\n  </div>\n</section>\n\n"
        }
        "transactions" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let txs = get(&l, "transactions").as_array().cloned().unwrap_or_default();
            let mut out = format!("\n\n\n<div class=\"pm-frag\" data-pm-title=\"💳 {}\">\n  ", te("txn_title"));
            if truthy(get(&l, "loadError")) {
                out += &format!("\n    <p class=\"pm-error\">{}</p>\n  ", te("common_history_load_failed"));
            } else if txs.is_empty() {
                out += &format!("\n    <p class=\"pm-empty\">{}</p>\n  ", te("txn_none"));
            } else {
                out += "\n    <ul class=\"pm-list\">\n      ";
                for tx in &txs {
                    let amount = js_num(tx.get("amount"));
                    let shown = format!("{}{}", if amount > 0.0 { "+" } else { "" }, locale_num(tx.get("amount"), en));
                    let desc = get(tx, "description");
                    let title = if truthy(desc) { text(desc) } else { js_str(tx, "type") };
                    let row = json!({"title": title, "tone": if amount > 0.0 { "won" } else { "lost" },
                        "rows": [[t("type"), js_str(tx, "type")],
                                 [t("description"), if truthy(desc) { text(desc) } else { "-".into() }],
                                 [t("amount"), shown.clone()],
                                 [t("date"), locale_date(tx.get("created_at"), en)]]});
                    let icon = match get(tx, "type").as_str() {
                        Some("deposit") => "💰", Some("withdraw") => "💸",
                        Some("lucky_wheel") => "🎡", Some("bet") => "🎲", _ => "✨",
                    };
                    out += &format!("\n      <li class=\"pm-item pm-rowlink\" role=\"button\" tabindex=\"0\" data-pm-row=\"{}\">\n        <span class=\"pm-item-ico\" aria-hidden=\"true\">{icon}</span>\n        <span class=\"pm-item-main\">{}<small>{}</small></span>\n        <span class=\"pm-chip{}\">{}</span>\n      </li>\n      ",
                        esc(&json!(row.to_string())),
                        esc(if truthy(desc) { desc } else { get(tx, "type") }),
                        esc(&json!(locale_day(tx.get("created_at"), en))),
                        if amount > 0.0 { " pm-chip-green" } else { "" },
                        esc(&json!(shown)));
                }
                out += &format!("\n    </ul>\n    <a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/transactions\">{} →</a>\n  ", te("view_all"));
            }
            out + "\n</div>\n"
        }
        "account-menu" => {
            let user = get(&l, "user");
            let name = if truthy(user) && truthy(get(user, "username")) { esc(get(user, "username")) } else { "Admin".into() };
            let lang_v = get(&l, "lang").as_str().unwrap_or("");
            format!("<div class=\"ui-menu\" id=\"{}\" role=\"menu\" aria-label=\"{}\">\n  <p class=\"ui-menu__label\">{name}</p>\n  <a class=\"ui-menu__item\" role=\"menuitem\" href=\"/profile\"><i class=\"fas fa-user\" aria-hidden=\"true\"></i><span>{}</span></a>\n  <a class=\"ui-menu__item\" role=\"menuitem\" href=\"/admin/2fa/setup\"><i class=\"fas fa-shield-halved\" aria-hidden=\"true\"></i><span>{}</span></a>\n  <div class=\"ui-menu__sep\" role=\"separator\"></div>\n  <p class=\"ui-menu__label\">{}</p>\n  <div class=\"adm-lang\" role=\"group\" aria-label=\"{}\">\n    <a href=\"/lang/bn\" class=\"{}\"{} lang=\"bn\">{}</a>\n    <a href=\"/lang/en\" class=\"{}\"{} lang=\"en\">English</a>\n  </div>\n  <button type=\"button\" class=\"ui-menu__item\" role=\"menuitem\" data-ui-theme-toggle aria-pressed=\"false\"><i class=\"fas fa-circle-half-stroke\" aria-hidden=\"true\"></i><span>{}</span></button>\n  <div class=\"ui-menu__sep\" role=\"separator\"></div>\n  <a class=\"ui-menu__item\" role=\"menuitem\" href=\"/\"><i class=\"fas fa-arrow-up-right-from-square\" aria-hidden=\"true\"></i><span>{}</span></a>\n  <a class=\"ui-menu__item ui-menu__item--danger\" role=\"menuitem\" href=\"/admin/logout\" data-confirm=\"{}\" data-confirm-danger data-confirm-ok=\"{}\"><i class=\"fas fa-arrow-right-from-bracket\" aria-hidden=\"true\"></i><span>{}</span></a>\n</div>\n",
                esc(get(&l, "menuId")), te("ash_account_menu"), te("ash_profile"), te("ash_2fa"),
                te("admin_ui_language"), te("admin_ui_language"),
                if lang_v == "bn" { "is-active" } else { "" }, if lang_v == "bn" { " aria-current=\"true\"" } else { "" }, te("als_bengali"),
                if lang_v == "en" { "is-active" } else { "" }, if lang_v == "en" { " aria-current=\"true\"" } else { "" },
                te("ash_toggle_theme"), te("admin_nav_back_to_site"),
                te("admin_logout_confirm_body"), te("admin_logout_confirm_button"), te("admin_ui_logout"))
        }
        "share" => {
            let user = get(&l, "user");
            let code = get(user, "referral_code");
            let share_url = format!("{}{}", text(get(&l, "baseUrl")),
                if truthy(user) && truthy(code) { format!("/register?ref={}", text(code)) } else { "/".into() });
            let share = get(&l, "share");
            let bonus = if truthy(share) { esc(get(share, "bonus")) } else { "20".into() };
            let msg = t("shr_message");
            let mut out = format!("\n<div class=\"pm-frag\" data-pm-title=\"📤 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  ",
                te("shr_title"));
            if !truthy(share) { out += &format!("<p class=\"pm-error\">{}</p>", te("common_stats_load_failed")); }
            out += &format!("\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">📤</div>\n    <div class=\"pm-hero-lbl\">{}</div>\n    <div class=\"pm-hero-sub\">{} {} {} <strong>{bonus} {}</strong>{}</div>\n  </div>\n  <h3 class=\"pm-h\">{}</h3>\n  <div class=\"pm-share\">\n    <a class=\"pm-btn\" href=\"https://wa.me/?text={}\" target=\"_blank\" rel=\"noopener noreferrer\">WhatsApp</a>\n    <a class=\"pm-btn\" href=\"https://www.facebook.com/sharer/sharer.php?u={}\" target=\"_blank\" rel=\"noopener noreferrer\">Facebook</a>\n    <a class=\"pm-btn\" href=\"https://t.me/share/url?url={}&text={}\" target=\"_blank\" rel=\"noopener noreferrer\">Telegram</a>\n    <button type=\"button\" class=\"pm-btn pm-btn-gold\" data-pm-copy=\"{}\" data-pm-copied=\"{}\">{}</button>\n  </div>\n  <div class=\"pm-copy\"><code class=\"pm-copy-txt\">{}</code></div>\n  ",
                te("shr_heading"), te("share_daily_pre"), te("prof_share"), te("share_daily_post"),
                te("taka"), te("share_daily_tail"), te("shr_where"),
                esc(&json!(encode_uri(&format!("{msg} {share_url}")))),
                esc(&json!(encode_uri(&share_url))),
                esc(&json!(encode_uri(&share_url))),
                esc(&json!(encode_uri(&msg))),
                esc(&json!(share_url.clone())), te("ref_link_copied"), te("shr_copy_link"),
                esc(&json!(share_url)));
            if truthy(share) && truthy(get(share, "claimed")) {
                out += &format!("\n  <div class=\"pm-note-card\"><strong>✅ {}</strong><div>{}</div></div>\n  ",
                    te("shr_claimed"), te("shr_come_back"));
            } else {
                out += &format!("\n  <p class=\"pm-sub\">{}</p>\n  <form class=\"pm-form\" action=\"/profile/share/claim\" method=\"POST\" data-pm-form data-pm-reload=\"share\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">🎁 {} {} ({bonus} {})</button>\n  </form>\n  ",
                    te("shr_after_share"), esc(&json!(or(get(&l, "csrfToken"), ""))),
                    te("prof_share"), te("share_claim_bonus"), te("taka"));
            }
            out + "\n</div>\n"
        }
        "support" => {
            let mut out = format!("<div class=\"pm-frag\" data-pm-title=\"🎧 {}\">\n  <ul class=\"pm-list pm-links\">\n",
                te("support_center"));
            for (href, icon, a, b, extra) in [
                ("/chat", "fa-headset", "customer_service", "live_chat_support", ""),
                ("/chat", "fa-circle-question", "help_center", "help_and_guides", ""),
                ("/notifications", "fa-envelope", "internal_messages", "your_notifications_messages", ""),
                ("/profile/feedback", "fa-comment-dots", "suggestions", "give_feedback", " data-pm=\"feedback\""),
            ] {
                out += &format!("    <li><a class=\"pm-link\" href=\"{href}\"{extra}><i class=\"fas {icon}\" aria-hidden=\"true\"></i><span><strong>{}</strong><small>{}</small></span><b aria-hidden=\"true\">›</b></a></li>\n",
                    te(a), te(b));
            }
            out += "  </ul>\n  \n  ";
            let cl = get(&l, "communityLinks");
            if truthy(get(cl, "telegram")) || truthy(get(cl, "facebook")) {
                out += &format!("\n  <h3 class=\"pm-h\"><i class=\"fas fa-bullhorn\" aria-hidden=\"true\"></i> {}</h3>\n  <ul class=\"pm-list pm-links\">\n    ",
                    te("community_title"));
                if truthy(get(cl, "telegram")) {
                    out += &format!("\n    <li><a class=\"pm-link\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-telegram-plane pm-ico-telegram\" aria-hidden=\"true\"></i><span><strong>{}</strong><small>{}</small></span><b aria-hidden=\"true\">›</b></a></li>\n    ",
                        esc(get(cl, "telegram")), te("community_telegram"), te("community_telegram_sub"));
                }
                out += "\n    ";
                if truthy(get(cl, "facebook")) {
                    out += &format!("\n    <li><a class=\"pm-link\" href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-facebook pm-ico-facebook\" aria-hidden=\"true\"></i><span><strong>{}</strong><small>{}</small></span><b aria-hidden=\"true\">›</b></a></li>\n    ",
                        esc(get(cl, "facebook")), te("community_facebook"), te("community_facebook_sub"));
                }
                out += "\n  </ul>\n  ";
            }
            out += &format!("\n  <h3 class=\"pm-h\"><i class=\"fas fa-circle-info\" aria-hidden=\"true\"></i> {}</h3>\n  <details class=\"pm-faq\"><summary>{}</summary><div>{}</div></details>\n  <details class=\"pm-faq\"><summary>{}</summary><div>{}</div></details>\n</div>\n",
                te("faq_title"), te("faq_deposit_time_q"), te("faq_deposit_time_a"),
                te("faq_withdraw_req_q"), te("faq_withdraw_req_a"));
            out
        }
        "admin-bottom-nav" => {
            let gid = get(get(&l, "adminCur"), "group").get("id").and_then(Value::as_str).unwrap_or("");
            let mut out = format!("<nav class=\"admin-bottom-nav\" id=\"adminBottomNav\" aria-label=\"{}\">\n", te("admin_bn_label"));
            for (group, href, icon, key, badge) in [
                ("dashboard", "/admin", "fa-gauge-high", "admin_bn_home", ""),
                ("payments", "/payment/admin/payments", "fa-wallet", "admin_bn_payments", "<span class=\"adm-badge\" data-live-badge=\"payments\"></span>"),
                ("users", "/admin/users", "fa-users", "admin_bn_users", ""),
                ("support", "/chat/admin", "fa-headset", "admin_bn_support", "<span class=\"adm-badge\" data-live-badge=\"chats\"></span>"),
            ] {
                let on = gid == group;
                out += &format!("  <a href=\"{href}\" class=\"{}\"{}><i class=\"fas {icon}\" aria-hidden=\"true\"></i><span>{}</span>{badge}</a>\n",
                    if on { "is-active" } else { "" }, if on { " aria-current=\"page\"" } else { "" }, te(key));
            }
            out += &format!("  <a href=\"#adminSidebar\" id=\"adminBnMore\" role=\"button\" aria-controls=\"adminSidebar\" aria-expanded=\"false\"><i class=\"fas fa-bars\" aria-hidden=\"true\"></i><span>{}</span></a>\n</nav>\n",
                te("admin_bn_more"));
            out
        }
        "logout-confirm" => format!("<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n  <meta charset=\"UTF-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n  <meta name=\"csrf-token\" content=\"{}\">\n  <title>{}</title>\n  <!-- Tailwind এখন বিল্ড-টাইমে কম্পাইল করা স্ট্যাটিক CSS (npm run build:css)।\n       আগে এখানে cdn.tailwindcss.com ছিল, যা Tailwind-এর ডকুমেন্টেশনেই প্রোডাকশনের\n       জন্য নিষিদ্ধ: ব্রাউজারে JIT কম্পাইলার চালাত (~৪০০KB JS + প্রতি লোডে কম্পাইল),\n       CDN ডাউন হলে স্টাইল ভেঙে যেত, আর CSP-তে বাইরের স্ক্রিপ্ট-সোর্স অনুমোদন করাত। -->\n  <link rel=\"stylesheet\" href=\"/css/tailwind.css?v={}\">\n</head>\n<body class=\"bg-[#0f172a] text-slate-200 min-h-screen flex items-center justify-center p-6\">\n  <div class=\"w-full max-w-sm bg-[#1e293b] border border-[#334155] rounded-xl p-6 text-center\">\n    <h1 class=\"text-lg font-semibold mb-2\">\n      {}\n    </h1>\n    <p class=\"text-sm text-slate-400 mb-5\">\n      {}\n    </p>\n    <form method=\"POST\" action=\"/logout\">\n      <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n      <button type=\"submit\"\n        class=\"w-full px-4 py-2.5 rounded-lg bg-red-600 hover:bg-red-500 text-white text-sm font-medium\">\n        {}\n      </button>\n    </form>\n    <a href=\"/\" class=\"inline-block mt-3 text-sm text-slate-400 hover:text-slate-200\">\n      {}\n    </a>\n  </div>\n</body>\n</html>\n",
            esc(&json!(or(get(&l, "lang"), "bn"))),
            esc(&json!(or(get(&l, "csrfToken"), ""))),
            te("auth_logout_confirm_title"),
            esc(&json!(or(get(&l, "assetVersion"), "dev"))),
            te("auth_logout_confirm_title"), te("auth_logout_confirm_body"),
            esc(&json!(or(get(&l, "csrfToken"), ""))),
            te("auth_logout_confirm_button"), te("common_cancel")),
        "csrf" => {
            let site = match l.get("siteName") { Some(v) => esc(v), None => "Bet420".into() };
            let v = esc(&json!(or(get(&l, "assetVersion"), "dev")));
            format!("<!DOCTYPE html>\n<html lang=\"bn\">\n<head>\n <meta charset=\"UTF-8\">\n <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n <title>{} - {site}</title>\n <link rel=\"stylesheet\" href=\"/css/fonts.css?v={v}\">\n <link rel=\"stylesheet\" href=\"/css/brand.css?v={v}\">\n <style nonce=\"{}\">\n   * {{ margin:0; padding:0; box-sizing:border-box; }}\n   body {{\n     background:#0a0a14;\n     color:#e8e8f0;\n     font-family:'Hind Siliguri',sans-serif;\n     display:flex; align-items:center; justify-content:center;\n     min-height:100vh; padding:20px;\n   }}\n   .error-box {{\n     background:#12121f;\n     border:1px solid #1e1e35;\n     border-radius:16px;\n     padding:40px 30px;\n     text-align:center;\n     max-width:400px;\n     width:100%;\n   }}\n   .error-icon {{ font-size:60px; margin-bottom:16px; }}\n   h1 {{ color:#e8003d; font-size:20px; margin-bottom:12px; }}\n   p {{ color:#aaa; font-size:14px; line-height:1.6; margin-bottom:24px; }}\n   .btn-home {{\n     display:inline-block;\n     background:linear-gradient(135deg,#f5c518,#e6a800);\n     color:#000;\n     padding:12px 28px;\n     border-radius:25px;\n     font-weight:700;\n     font-size:15px;\n     text-decoration:none;\n   }}\n   .btn-back {{\n     display:inline-block;\n     color:#9c9cc8;\n     font-size:13px;\n     margin-top:12px;\n     text-decoration:none;\n   }}\n </style>\n</head>\n<body>\n <div class=\"error-box\">\n   <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--page\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"{site}\" decoding=\"async\"></picture>\n   <div class=\"error-icon\">🚫</div>\n   <h1>{}</h1>\n   <p>{}</p>\n   <a href=\"/\" class=\"btn-home\">🏠 {}</a>\n   <br>\n   <a href=\"/\" data-history-back=\"1\" class=\"btn-back\">← {}</a>\n </div>\n<script src=\"/js/views/errors-csrf.js\"></script>\n</body>\n</html>\n",
                te("csrf_invalid_token"), esc(get(&l, "cspNonce")),
                te("csrf_invalid_token"), te("csrf_expired"), te("csrf_home"), te("csrf_back"))
        }
        "error" => {
            let v = esc(&json!(or(get(&l, "assetVersion"), "dev")));
            let msg = if truthy(get(&l, "message")) { esc(get(&l, "message")) } else { te("server_error") };
            let req = if truthy(get(&l, "requestId")) {
                format!("<p class=\"req-id\">{}: {}</p>", te("error_request_id"), esc(get(&l, "requestId")))
            } else { String::new() };
            format!("\n<!DOCTYPE html>\n<html lang=\"bn\">\n<head>\n <meta charset=\"UTF-8\">\n <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n <title>{} - {}</title>\n <link rel=\"stylesheet\" href=\"/css/fonts.css?v={v}\">\n <link rel=\"stylesheet\" href=\"/css/brand.css?v={v}\">\n <style nonce=\"{}\">\n   * {{ margin:0; padding:0; box-sizing:border-box; }}\n   body {{\n     background:#0a0a14;\n     color:#e8e8f0;\n     font-family:'Hind Siliguri',sans-serif;\n     display:flex; align-items:center; justify-content:center;\n     min-height:100vh; padding:20px;\n   }}\n   .error-box {{\n     background:#12121f;\n     border:1px solid #1e1e35;\n     border-radius:16px;\n     padding:40px 30px;\n     text-align:center;\n     max-width:380px;\n     width:100%;\n   }}\n   .error-icon {{ font-size:60px; margin-bottom:16px; }}\n   h1 {{ color:#e8003d; font-size:22px; margin-bottom:12px; }}\n   p {{ color:#aaa; font-size:14px; line-height:1.6; margin-bottom:24px; }}\n   .req-id {{ font-size:11px; color:#8a8aa8; word-break:break-all; }}\n   .btn-home {{\n     display:inline-block;\n     background:linear-gradient(135deg,#f5c518,#e6a800);\n     color:#000;\n     padding:12px 28px;\n     border-radius:25px;\n     font-weight:700;\n     font-size:15px;\n     text-decoration:none;\n   }}\n   .btn-back {{\n     display:inline-block;\n     color:#9c9cc8;\n     font-size:13px;\n     margin-top:12px;\n     text-decoration:none;\n   }}\n </style>\n</head>\n<body>\n <div class=\"error-box\">\n   <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--page\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"{}\" decoding=\"async\"></picture>\n   <div class=\"error-icon\">⚠️</div>\n   <h1>{}</h1>\n   <p>{msg}</p>\n   {req}\n   <a href=\"/\" class=\"btn-home\">🏠 {}</a>\n   <br>\n   <a href=\"/\" data-history-back=\"1\" class=\"btn-back\">← {}</a>\n </div>\n<script src=\"/js/views/error.js\"></script>\n</body>\n</html>\n",
                te("error_title"), esc(get(&l, "siteName")),
                esc(&json!(or(get(&l, "cspNonce"), ""))),
                esc(get(&l, "siteName")), te("error_title"),
                te("go_to_homepage"), te("go_back"))
        }
        "security-card-add" => format!("\n<div class=\"pm-frag\" data-pm-title=\"💳 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-cardadd\" action=\"/profile/add-bank-card\" method=\"POST\" data-pm-form data-pm-reload=\"security-card-add\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <input type=\"hidden\" name=\"wallet_kind\" value=\"ewallet\">\n    <label class=\"pm-label\">{}\n      <select class=\"pm-input\" name=\"bank_name\" required>\n        <option value=\"\">{}</option>\n        <option value=\"bKash\">bKash</option>\n        <option value=\"Nagad\">Nagad</option>\n        <option value=\"Rocket\">Rocket</option>\n        <option value=\"Bank Account\">{}</option>\n      </select>\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"text\" name=\"account_number\" placeholder=\"{}\" required>\n    </label>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n  </form>\n</div>\n",
            te("add_new_card"), esc(&json!(or(get(&l, "csrfToken"), ""))), te("select_payment_method"), te("select_payment_method"),
            te("ui_local_bank"), te("cw_account_label"), te("account_number_placeholder_alt"), te("add_card_btn")),
        "security-pin-reset" => format!("\n<div class=\"pm-frag\" data-pm-title=\"🔐 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secpass\" action=\"/profile/withdraw-pin/reset\" method=\"POST\" data-pm-form data-pm-reload=\"security-pin-reset\" data-pin-submit>\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"accountPassword\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"newPin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"confirmNewPin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <p class=\"pm-sub\">{}</p>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide pin-submit-btn\">{}</button>\n  </form>\n</div>\n",
            te("reset_pin_btn"), esc(&json!(or(get(&l, "csrfToken"), ""))), te("account_password"), te("new_pin"),
            te("confirm_new_pin"), te("pin_rules_hint"), te("reset_pin_btn")),
        "security-pin-change" => format!("\n<div class=\"pm-frag\" data-pm-title=\"🔐 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secpass\" action=\"/profile/withdraw-pin/change\" method=\"POST\" data-pm-form data-pm-reload=\"security-pin-change\" data-pin-submit>\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"currentPin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"newPin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">{}\n      <input class=\"pm-input\" type=\"password\" name=\"confirmNewPin\" inputmode=\"numeric\" pattern=\"\\d{{6}}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <p class=\"pm-sub\">{}</p>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide pin-submit-btn\">{}</button>\n  </form>\n</div>\n",
            te("change_pin_btn"), esc(&json!(or(get(&l, "csrfToken"), ""))), te("current_pin"), te("new_pin"),
            te("confirm_new_pin"), te("pin_rules_hint"), te("change_pin_btn")),
        "modal" => {
            let id = esc(get(&l, "modalId"));
            format!("<div class=\"ui-modal-overlay\" id=\"{id}\" data-ui-modal hidden>\n  <div class=\"ui-modal{}\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"{id}-title\">\n    <div class=\"ui-modal__head\">\n      {}\n      <div class=\"u-grow\"><h2 class=\"ui-modal__title\" id=\"{id}-title\">{}</h2>{}</div>\n      <button type=\"button\" class=\"ui-modal__close\" data-ui-modal-close aria-label=\"{}\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n    </div>\n    <div class=\"ui-modal__body\">{}</div>\n    {}\n  </div>\n</div>\n",
                if truthy(get(&l, "modalWide")) { " ui-modal--wide" } else { "" },
                if truthy(get(&l, "modalIcon")) {
                    format!("<span class=\"ui-modal__icon{}\" aria-hidden=\"true\"><i class=\"fas {}\"></i></span>",
                        esc(&json!(if truthy(get(&l, "modalTone")) { format!(" ui-modal__icon--{}", text(get(&l, "modalTone"))) } else { String::new() })),
                        esc(get(&l, "modalIcon")))
                } else { String::new() },
                esc(get(&l, "modalTitle")),
                if truthy(get(&l, "modalText")) { format!("<p class=\"ui-modal__text\">{}</p>", esc(get(&l, "modalText"))) } else { String::new() },
                te("aui_close"), or(get(&l, "modalBody"), ""),
                if truthy(get(&l, "modalFoot")) { format!("<div class=\"ui-modal__foot\">{}</div>", text(get(&l, "modalFoot"))) } else { String::new() })
        }
        "stats" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let s = get(&l, "stats");
            if truthy(get(&l, "loadError")) || !truthy(s) {
                format!("\n\n<div class=\"pm-frag\" data-pm-title=\"📊 {}\">\n  \n    <p class=\"pm-error\">{}</p>\n  \n</div>\n",
                    te("st_title"), te("common_history_load_failed"))
            } else {
                let (won, lost) = (js_num(s.get("won")), js_num(s.get("lost")));
                let settled = won + lost;
                let rate = if settled != 0.0 && !settled.is_nan() { (won / settled * 100.0).round() } else { 0.0 };
                format!("\n\n<div class=\"pm-frag\" data-pm-title=\"📊 {}\">\n  \n    \n    <div class=\"pm-hero\">\n      <div class=\"pm-hero-ico\" aria-hidden=\"true\">📊</div>\n      <div class=\"pm-hero-lbl\">{}</div>\n      <div class=\"pm-hero-num\">{}%</div>\n      <div class=\"pm-hero-sub\">{}: {} / {}</div>\n    </div>\n    <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"{}\"><i data-pm-w=\"{}\"></i></div>\n    <dl class=\"pm-kv\">\n      <div><dt>{}</dt><dd>{}</dd></div>\n      <div><dt>{}</dt><dd>{}</dd></div>\n      <div><dt>{}</dt><dd>{}</dd></div>\n      <div><dt>{}</dt><dd>{}</dd></div>\n      <div><dt>{}</dt><dd>{}</dd></div>\n    </dl>\n    <a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/stats\">{} →</a>\n  \n</div>\n",
                    te("st_title"), te("st_win_rate"), num_str(rate), te("st_win_loss"), esc(get(s, "won")), esc(get(s, "lost")),
                    num_str(rate), num_str(rate),
                    te("st_total_bets"), esc(&json!(as_shown(s.get("total"), en))),
                    te("hist_status_pending"), esc(&json!(as_shown(s.get("pending"), en))),
                    te("st_total_staked"), esc(&json!(as_shown(s.get("total_staked"), en))),
                    te("st_total_won"), esc(&json!(as_shown(s.get("total_won_amount"), en))),
                    te("st_net"), esc(&json!(format!("{}{}", if js_num(s.get("net_profit")) > 0.0 { "+" } else { "" }, as_shown(s.get("net_profit"), en)))),
                    te("st_filter"))
            }
        }
        "history" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let bets = get(&l, "bets").as_array().cloned().unwrap_or_default();
            let mut out = format!("\n\n\n<div class=\"pm-frag\" data-pm-title=\"🎲 {}\">\n  ", te("hist_betting_record"));
            if truthy(get(&l, "loadError")) {
                out += &format!("\n    <p class=\"pm-error\">{}</p>\n  ", te("common_history_load_failed"));
            } else if bets.is_empty() {
                out += &format!("\n    <p class=\"pm-empty\">{}</p>\n  ", te("hist_no_bets"));
            } else {
                out += "\n    <ul class=\"pm-list\">\n      ";
                for b in &bets {
                    let status = get(b, "status").as_str().unwrap_or("");
                    let st = t(match status { "won" => "hist_won", "lost" => "hist_lost", _ => "hist_status_pending" });
                    let nm = if truthy(get(b, "team_a")) && truthy(get(b, "team_b")) {
                        format!("{} vs {}", text(get(b, "team_a")), text(get(b, "team_b")))
                    } else if truthy(get(b, "title")) { text(get(b, "title")) } else { t("hist_match") };
                    let row = json!({"title": nm, "tone": match status { "won" => "won", "lost" => "lost", _ => "" },
                        "rows": [[t("status_label"), st],
                                 [t("mybets_selection"), if truthy(get(b, "runner")) { js_str(b, "runner") } else { "-".into() }],
                                 [t("hist_odd"), js_str(b, "odd")],
                                 [t("stake_label"), js_str(b, "stake")],
                                 [t("date"), locale_date(b.get("created_at"), en)]]}).to_string();
                    out += &format!("\n      \n      \n      <li class=\"pm-item pm-rowlink\" role=\"button\" tabindex=\"0\" data-pm-row=\"{}\">\n        <span class=\"pm-item-main\">{}<small>{} · {} {}</small></span>\n        <span class=\"pm-chip{}\">{}</span>\n      </li>\n      ",
                        esc(&json!(row)), esc(&json!(nm)), esc(get(b, "runner")), te("hist_odd"), esc(get(b, "odd")),
                        if status == "won" { " pm-chip-green" } else { "" }, esc(&json!(st)));
                }
                out += &format!("\n    </ul>\n    <a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/history\">{} →</a>\n  ", te("view_all"));
            }
            out + "\n</div>\n"
        }
        "streak" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let s = get(&l, "streak");
            if !truthy(s) {
                format!("\n\n<div class=\"pm-frag\" data-pm-title=\"🔥 {}\"><p class=\"pm-error\">{}</p></div>\n\n",
                    te("stk_title"), te("stk_load_error"))
            } else {
                let mut out = format!("\n\n<div class=\"pm-frag\" data-pm-title=\"🔥 {}\">\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🔥</div>\n    <div class=\"pm-hero-lbl\">{}</div>\n    <div class=\"pm-hero-num\">{}</div>\n    <div class=\"pm-hero-sub\">{}</div>\n  </div>\n  ",
                    te("stk_title"), te("stk_current"), esc(get(s, "current")),
                    esc(&json!(js_replace(&t("stk_best"), "{value}", &js_str(s, "best")))));
                if truthy(get(s, "nextMilestone")) {
                    let detail = js_replace(&js_replace(&t("stk_next_detail"), "{n}",
                        &num_str(js_num(s.get("nextMilestone")) - js_num(s.get("current")))),
                        "{mult}", &js_str(s, "nextMultiplier"));
                    out += &format!("\n  <div class=\"pm-note-card\">\n    <strong>{}</strong>\n    <div>{}</div>\n  </div>\n  ",
                        te("stk_next_needed"), esc(&json!(detail)));
                }
                out += &format!("\n  <h3 class=\"pm-h\">🎯 {}</h3>\n  <ul class=\"pm-list\">\n    ", te("stk_milestones"));
                for m in get(s, "milestones").as_array().cloned().unwrap_or_default() {
                    let reached = js_num(s.get("current")) >= js_num(m.get("streak"));
                    out += &format!("\n    <li class=\"pm-item{}\">\n      <span class=\"pm-item-main\">{} {}</span>\n      {}\n    </li>\n    ",
                        if reached { " pm-on" } else { "" }, if reached { "✅" } else { "🔒" },
                        esc(&json!(js_replace(&t("stk_wins_in_row"), "{n}", &js_str(&m, "streak")))),
                        if reached { format!("<span class=\"pm-chip pm-chip-gold\">{}x 🪙</span>", esc(get(&m, "multiplier"))) }
                        else { format!("<span class=\"pm-chip\">{}</span>", te("claim")) });
                }
                out += &format!("\n  </ul>\n  <h3 class=\"pm-h\">🧾 {}</h3>\n  ", te("stk_history"));
                let hist = get(s, "history").as_array().cloned().unwrap_or_default();
                if !hist.is_empty() {
                    out += "\n  <ul class=\"pm-list\">\n    ";
                    for h in &hist {
                        out += &format!("\n    <li class=\"pm-item\">\n      <span class=\"pm-item-main\">{}<small>{}</small></span>\n      <span class=\"pm-chip pm-chip-green\">+{}</span>\n    </li>\n    ",
                            esc(get(h, "description")), esc(&json!(locale_day(h.get("created_at"), en))), esc(get(h, "amount")));
                    }
                    out += "\n  </ul>\n  ";
                } else {
                    out += &format!("<p class=\"pm-empty\">{}</p>", te("stk_no_history"));
                }
                out += &format!("\n  <p class=\"pm-foot\">{}<br>{}</p>\n</div>\n\n", te("stk_info_1"), te("stk_info_2"));
                out
            }
        }
        "pagination" => {
            let page = parse_int(&l, "pgPage").max(1);
            let total = parse_int(&l, "pgTotal").max(1);
            if total <= 1 { return String::new(); }
            let param = or(get(&l, "pgParam"), "page");
            let base = if truthy(get(&l, "pgBase")) { text(get(&l, "pgBase")) }
                else if truthy(get(&l, "currentPath")) { text(get(&l, "currentPath")) } else { String::new() };
            let href = |p: i64| {
                let mut q: Vec<(String, Value)> = get(&l, "pgQuery").as_object()
                    .map(|o| o.iter().map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
                if let Some(slot) = q.iter_mut().find(|(k, _)| *k == param) { slot.1 = json!(p); }
                else { q.push((param.clone(), json!(p))); }
                let qs = q.iter().filter(|(_, v)| !v.is_null() && v.as_str() != Some(""))
                    .map(|(k, v)| format!("{}={}", encode_uri(k), encode_uri(&text(v))))
                    .collect::<Vec<_>>().join("&");
                format!("{base}{}", if qs.is_empty() { String::new() } else { format!("?{qs}") })
            };
            let mut pages: Vec<Option<i64>> = Vec::new();
            for i in 1..=total {
                if i == 1 || i == total || (i - page).abs() <= 1 { pages.push(Some(i)); }
                else if pages.last() != Some(&None) { pages.push(None); }
            }
            let btn = |p: i64, label: &str, icon: &str, off: bool| format!(
                "<a class=\"ui-pager__btn{}\" href=\"{}\" aria-label=\"{}\"{}><i class=\"fas {icon}\" aria-hidden=\"true\"></i></a>",
                if off { " is-disabled" } else { "" }, esc(&json!(href(p))), te(label),
                if off { " aria-disabled=\"true\" tabindex=\"-1\"" } else { "" });
            let mut out = format!("<nav class=\"ui-pager\" aria-label=\"{}\">\n  {}\n  ",
                te("aui_pagination"), btn((page - 1).max(1), "aui_prev_page", "fa-chevron-left", page <= 1));
            for p in pages {
                match p {
                    None => out += "<span class=\"ui-pager__gap\" aria-hidden=\"true\">…</span>",
                    Some(p) => out += &format!("<a class=\"ui-pager__btn{}\" href=\"{}\"{}>{p}</a>",
                        if p == page { " is-current" } else { "" }, esc(&json!(href(p))),
                        if p == page { " aria-current=\"page\"" } else { "" }),
                }
            }
            out += &format!("\n  {}\n</nav>\n", btn((page + 1).min(total), "aui_next_page", "fa-chevron-right", page >= total));
            out
        }
        "responsible" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let rg = get(&l, "rg");
            let csrf = esc(&json!(or(get(&l, "csrfToken"), "")));
            let mut out = format!("\n<div class=\"pm-frag\" data-pm-title=\"🛡️ {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  ", te("rg_title"));
            if truthy(get(&l, "loadError")) {
                out += &format!("<p class=\"pm-error\" role=\"alert\">{}</p>", te("common_stats_load_failed"));
            }
            out += &format!("\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🛡️</div>\n    <div class=\"pm-hero-lbl\">{}</div>\n    <div class=\"pm-hero-sub\">{}</div>\n  </div>\n\n  <h3 class=\"pm-h\">💰 {}</h3>\n  <p class=\"pm-sub\">{}</p>\n  ",
                te("rg_hero_title"), te("rg_hero_sub"), te("rg_deposit_limit"), te("rg_deposit_limit_desc"));
            if truthy(rg) && truthy(get(rg, "daily_deposit_limit")) {
                let strong = format!("<strong>{}</strong>", locale_num(rg.get("daily_deposit_limit"), en));
                out += &format!("\n  <p class=\"pm-note-card\">{}</p>\n  ", js_replace(&t("rg_current_limit"), "{value}", &strong));
            }
            out += &format!("\n  <form class=\"pm-form\" action=\"/profile/responsible/deposit-limit\" method=\"POST\" data-pm-form data-pm-reload=\"responsible\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n    <input class=\"pm-input\" type=\"number\" name=\"limit\" inputmode=\"numeric\" placeholder=\"{}\" min=\"0\">\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n  </form>\n\n  <h3 class=\"pm-h\">⏸️ {}</h3>\n  <p class=\"pm-sub\">{}</p>\n  ",
                te("rg_limit_placeholder"), te("rg_set_limit"), te("rg_self_exclusion"), te("rg_self_exclusion_desc"));
            let until = get(rg, "self_exclude_until");
            if truthy(rg) && truthy(until) && date_ms(Some(until)).is_some_and(|ms| ms as f64 > now_ms()) {
                let msg = js_replace(&t("rg_excluded_until"), "{date}", &locale_day(Some(until), en));
                out += &format!("\n  <p class=\"pm-msg pm-msg-err\">{}</p>\n  ", esc(&json!(msg)));
            } else {
                out += &format!("\n  \n  <form class=\"pm-form\" action=\"/profile/responsible/self-exclude\" method=\"POST\" data-confirm=\"{}\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n    <select class=\"pm-input\" name=\"days\" aria-label=\"{}\">\n      <option value=\"1\">{}</option>\n      <option value=\"7\">{}</option>\n      <option value=\"30\">{}</option>\n      <option value=\"90\">{}</option>\n    </select>\n    <button type=\"submit\" class=\"pm-btn pm-btn-danger pm-wide\">{}</button>\n  </form>\n  ",
                    te("rg_confirm"), te("rg_self_exclusion"), te("rg_days_1"), te("rg_days_7"),
                    te("rg_days_30"), te("rg_days_90"), te("rg_take_break"));
            }
            out + &format!("\n  <p class=\"pm-sub pm-center\">{}<br>{}</p>\n</div>\n",
                te("rg_footer_warning"), te("rg_footer_help"))
        }
        "agent-statement" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = format!("<div class=\"ui-table-scroll\">\n  <table class=\"ui-table ag-statement\">\n    <thead>\n      <tr>\n        <th>{}</th>\n        <th class=\"u-num\">{}</th>\n        <th class=\"u-num\">{}</th>\n        <th class=\"u-num\">{}</th>\n        <th class=\"u-num\">{}</th>\n        <th class=\"u-num\">{}</th>\n        <th>{}</th>\n        <th>{}</th>\n      </tr>\n    </thead>\n    <tbody>\n      ",
                te("agent_col_date"), te("agent_kind_admin_credit"), te("agent_kind_user_credit"),
                te("agent_kind_admin_debit"), te("agent_kind_user_debit"), te("agent_col_balance"),
                te("agent_col_note"), te("agent_col_from_to"));
            let ledger = get(&l, "ledger").as_array().cloned().unwrap_or_default();
            if ledger.is_empty() {
                out += &format!("\n        <tr><td colspan=\"8\"><div class=\"ui-empty\">{}</div></td></tr>\n      ", te("agent_ledger_empty"));
            }
            for row in &ledger {
                let kind = get(row, "kind").as_str().unwrap_or("");
                let user = or(get(row, "user_username"), "—");
                let agent = text(get(&l, "agentName"));
                let admin = t("agent_upline_admin");
                let flow = match kind {
                    "admin_credit" => format!("{admin} → {agent}"),
                    "admin_debit" => format!("{agent} → {admin}"),
                    "user_credit" => format!("{agent} → {user}"),
                    _ => format!("{user} → {agent}"),
                };
                let dt = if en { gb_datetime(row.get("created_at")) } else { locale_date(row.get("created_at"), false) };
                out += &format!("\n        <tr>\n          <td class=\"u-small\">{}</td>\n          ", esc(&json!(dt)));
                for k in ["admin_credit", "user_credit", "admin_debit", "user_debit"] {
                    let inflow = k == "admin_credit" || k == "user_debit";
                    if kind == k {
                        out += &format!("\n            <td class=\"u-num {}\">{}</td>\n          ",
                            if inflow { "u-success" } else { "u-danger" }, money2(get(row, "amount")));
                    } else {
                        out += "\n            <td class=\"u-num ag-statement__dash\">-</td>\n          ";
                    }
                }
                out += &format!("\n          <td class=\"u-num u-strong\">{}</td>\n          <td class=\"u-small\">{}</td>\n          <td class=\"u-small\">{}</td>\n        </tr>\n      ",
                    money2(get(row, "balance_after")), esc(&json!(or(get(row, "note"), ""))), esc(&json!(flow)));
            }
            out + "\n    </tbody>\n  </table>\n</div>\n"
        }
        "filter-bar" => {
            let action = if truthy(get(&l, "fbAction")) { text(get(&l, "fbAction")) }
                else { or(get(&l, "currentPath"), "") };
            let mut out = format!("<form class=\"ui-filterbar\" method=\"GET\" action=\"{}\" role=\"search\">\n  ", esc(&json!(action)));
            if let Some(hidden) = get(&l, "fbHidden").as_object() {
                for (k, v) in hidden {
                    if !v.is_null() && v.as_str() != Some("") {
                        out += &format!("<input type=\"hidden\" name=\"{}\" value=\"{}\">", esc(&json!(k)), esc(v));
                    }
                }
            }
            out += "\n  ";
            let search = get(&l, "fbSearch");
            if truthy(search) {
                let ph = if truthy(get(search, "placeholder")) { esc(get(search, "placeholder")) } else { te("aui_search") };
                out += &format!("  <div class=\"ui-filterbar__search\">\n    <label class=\"sr-only\" for=\"fb-{0}\">{1}</label>\n    <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n    <input class=\"ui-input\" type=\"search\" id=\"fb-{0}\" name=\"{0}\" value=\"{2}\" placeholder=\"{1}\">\n  </div>\n  ",
                    esc(get(search, "name")), ph, esc(&json!(or(get(search, "value"), ""))));
            }
            out += "  ";
            let dates = get(&l, "fbDates");
            if truthy(dates) {
                out += &format!("  <div class=\"ui-filterbar__dates\">\n    <label class=\"sr-only\" for=\"fb-from\">{0}</label>\n    <input class=\"ui-input\" type=\"date\" id=\"fb-from\" name=\"{1}\" value=\"{2}\" aria-label=\"{0}\">\n    <span class=\"u-text-2\" aria-hidden=\"true\">–</span>\n    <label class=\"sr-only\" for=\"fb-to\">{3}</label>\n    <input class=\"ui-input\" type=\"date\" id=\"fb-to\" name=\"{4}\" value=\"{5}\" aria-label=\"{3}\">\n  </div>\n  ",
                    te("aui_date_from"), esc(&json!(or(get(dates, "fromName"), "from"))),
                    esc(&json!(or(get(dates, "fromValue"), ""))), te("aui_date_to"),
                    esc(&json!(or(get(dates, "toName"), "to"))), esc(&json!(or(get(dates, "toValue"), ""))));
            }
            out += &format!("  {}\n  ", or(get(&l, "fbExtraHtml"), ""));
            if truthy(search) || truthy(dates) || truthy(get(&l, "fbExtraHtml")) {
                out += &format!("  <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-filter\" aria-hidden=\"true\"></i><span>{}</span></button>\n  ", te("aui_apply_filter"));
            }
            out += "  ";
            let chips = get(&l, "fbChips").as_array().cloned().unwrap_or_default();
            if !chips.is_empty() {
                out += &format!("  <div class=\"ui-filterbar__chips\" role=\"group\" aria-label=\"{}\">\n    ", te("aui_status_filter"));
                for c in &chips {
                    let active = truthy(get(c, "active"));
                    out += &format!("    <a class=\"ui-chip{}\" href=\"{}\"{}><span>{}</span>",
                        if active { " is-active" } else { "" }, esc(get(c, "href")),
                        if active { " aria-current=\"true\"" } else { "" }, esc(get(c, "label")));
                    if let Some(count) = c.get("count").filter(|v| !v.is_null()) {
                        out += &format!("<span class=\"ui-chip__count\">{}</span>", esc(count));
                    }
                    out += "</a>\n    ";
                }
                out += "  </div>\n  ";
            }
            out + "</form>\n"
        }
        "vip" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let vip = get(&l, "vip");
            if !truthy(vip) {
                return format!("\n\n<div class=\"pm-frag\" data-pm-title=\"👑 {}\"><p class=\"pm-error\">{}</p></div>\n\n",
                    te("vip_program"), te("common_stats_load_failed"));
            }
            let mut out = format!("\n\n<div class=\"pm-frag\" data-pm-title=\"👑 {}\">\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">👑</div>\n    <div class=\"pm-hero-lbl\">{}</div>\n    <div class=\"pm-hero-sub\">{} {}</div>\n  </div>\n\n\n",
                te("vip_program"), esc(get(get(vip, "current"), "name")), te("vip_level"), esc(get(vip, "level")));
            let cards = get(&l, "cards").as_array().cloned().unwrap_or_default();
            if !cards.is_empty() {
                out += &format!("\n<section class=\"vsc-wrap\" aria-label=\"{}\"\n  data-vsc-hint=\"{}\" data-vsc-error=\"{}\" data-vsc-won=\"{}\">\n  <h3 class=\"vsc-title\">🎁 {}</h3>\n  <div class=\"vsc-list\">\n    ",
                    te("vip_gift_cards"), te("vip_card_scratch_hint"), te("vip_card_error"), te("vip_card_won"), te("vip_gift_cards"));
                for c in &cards {
                    let claimed = truthy(get(c, "claimed"));
                    out += &format!("\n    <div class=\"vsc-card{}\" data-vsc-id=\"{}\">\n      <div class=\"vsc-prize\">\n        <span class=\"vsc-amt\">{}</span>\n        <small class=\"vsc-lbl\">VIP {} — {}</small>\n      </div>\n      ",
                        if claimed { " vsc-done" } else { "" }, esc(get(c, "id")),
                        if claimed { esc(&json!(format!("৳{}", locale_num(c.get("amount"), en)))) } else { String::new() },
                        if truthy(get(c, "level_name")) { esc(get(c, "level_name")) } else { esc(get(c, "to_level")) },
                        if claimed { te("vip_card_won") } else { te("upgrade_bonus") });
                    if !claimed {
                        out += &format!("\n      <canvas class=\"vsc-cover\" aria-hidden=\"true\"></canvas>\n      <button type=\"button\" class=\"vsc-open\">{}</button>\n      ", te("vip_card_scratch_hint"));
                    }
                    out += "\n    </div>\n    ";
                }
                out += "\n  </div>\n</section>\n";
            }
            out += &format!("\n  <div class=\"pm-row\"><span>{}</span><strong>{}</strong></div>\n  <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"1000\" aria-valuenow=\"{}\"><i data-pm-w=\"{}\"></i></div>\n  <div class=\"pm-sub\">{} {} / {}</div>\n  ",
                te("total_turnover"), esc(&json!(locale_num(vip.get("totalTurnover"), en))),
                esc(get(vip, "progress")), num_str(clamp_js(js_num(vip.get("progress")) / 10.0, 0.0, 100.0)),
                te("progress_label"), esc(get(vip, "progress")), te("vip_progress_max"));
            if truthy(get(vip, "next")) {
                out += &format!("\n  <p class=\"pm-note-card\">{} <strong>{}</strong> {} <strong>{}</strong> {}</p>\n  ",
                    te("next_level"), esc(get(get(vip, "next"), "name")), te("need_more"),
                    esc(&json!(locale_num(vip.get("toNext"), en))), te("turnover_required"));
            } else {
                out += &format!("<p class=\"pm-note-card\">{}</p>", te("max_vip_reached"));
            }
            out += &format!("\n  <a class=\"pm-btn pm-wide\" href=\"/profile/loyalty\" data-pm=\"loyalty\">⭐ {}</a>\n  <h3 class=\"pm-h\">{}</h3>\n  <ul class=\"pm-list\">\n    ",
                te("loy_title"), te("vip_levels"));
            for lv in get(vip, "levels").as_array().cloned().unwrap_or_default() {
                let cur = strict_eq(lv.get("level"), vip.get("level"));
                let reached = js_num(vip.get("totalTurnover")) >= js_num(lv.get("min_turnover"));
                out += &format!("\n    <li class=\"pm-item{}\">\n      <span class=\"pm-item-main\">{} {} ({} {})<small>{} {}</small></span>\n      ",
                    if cur { " pm-cur" } else if reached { " pm-on" } else { "" },
                    if reached { "✅" } else { "🔒" }, esc(get(&lv, "name")),
                    te("level_paren"), esc(get(&lv, "level")), te("turnover_label"),
                    esc(&json!(locale_num(lv.get("min_turnover"), en))));
                if js_num(lv.get("upgrade_bonus")) > 0.0 {
                    out += &format!("<span class=\"pm-chip pm-chip-gold\">+{} {}</span>", esc(get(&lv, "upgrade_bonus")), te("upgrade_bonus"));
                }
                out += "\n    </li>\n    ";
            }
            out + "\n  </ul>\n</div>\n\n"
        }
        "home-hub-css" => HUB_CSS.into(),
        "form-field" => {
            let id = if truthy(get(&l, "ffId")) { text(get(&l, "ffId")) }
                else { format!("ff-{}", string_of(l.get("ffName")).chars()
                    .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c.to_string() } else { "-".repeat(c.len_utf16()) })
                    .collect::<String>()) };
            let ty = or(get(&l, "ffType"), "text");
            let err = get(&l, "ffError");
            let desc = [if truthy(get(&l, "ffHelp")) { format!("{id}-help") } else { String::new() },
                        if truthy(err) { format!("{id}-err") } else { String::new() }]
                .into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            let mut attrs = get(&l, "ffAttrs").as_object().cloned().unwrap_or_default();
            attrs.insert("aria-invalid".into(), if truthy(err) { json!("true") } else { Value::Null });
            attrs.insert("aria-describedby".into(), if desc.is_empty() { Value::Null } else { json!(desc) });
            attrs.insert("required".into(), json!(truthy(get(&l, "ffRequired"))));
            attrs.insert("disabled".into(), json!(truthy(get(&l, "ffDisabled"))));
            let extra = crate::admin_ui::call(&json!({"op":"attrs","args":[Value::Object(attrs)]}));
            let extra = extra.as_str().unwrap_or("");
            let value = match l.get("ffValue") { None | Some(Value::Null) => String::new(), Some(v) => esc(v) };
            let placeholder = esc(&json!(or(get(&l, "ffPlaceholder"), "")));
            let mut out = format!("<div class=\"ui-field{}{}\">\n  <label class=\"ui-label\" for=\"{}\">{}{}</label>\n  ",
                if truthy(err) { " is-invalid" } else { "" },
                if truthy(get(&l, "ffFull")) { " ui-form-grid__full" } else { "" },
                esc(&json!(id.clone())), esc(get(&l, "ffLabel")),
                if truthy(get(&l, "ffRequired")) { "<span class=\"ui-label__req\" aria-hidden=\"true\">*</span>" } else { "" });
            if ty == "select" {
                out += &format!("  <select class=\"ui-select\" id=\"{}\" name=\"{}\"{}>\n    ",
                    esc(&json!(id.clone())), esc(get(&l, "ffName")), extra);
                for o in get(&l, "ffOptions").as_array().cloned().unwrap_or_default() {
                    let sel = match o.get("selected") {
                        Some(s) => truthy(s),
                        None => string_of(o.get("value")) == string_of(l.get("ffValue")),
                    };
                    out += &format!("    <option value=\"{}\"{}>{}</option>\n    ",
                        esc(get(&o, "value")), if sel { " selected" } else { "" }, esc(get(&o, "label")));
                }
                out += "  </select>\n  ";
            } else if ty == "textarea" {
                out += &format!("  <textarea class=\"ui-textarea\" id=\"{}\" name=\"{}\" rows=\"{}\" placeholder=\"{}\"{}>{}</textarea>\n  ",
                    esc(&json!(id.clone())), esc(get(&l, "ffName")),
                    esc(&json!(or(get(&l, "ffRows"), "4"))), placeholder, extra, value);
            } else if truthy(get(&l, "ffSecret")) {
                out += &format!("  <div class=\"ui-secret\">\n    <input class=\"ui-input\" id=\"{0}\" name=\"{1}\" type=\"password\" value=\"{2}\" placeholder=\"{3}\" autocomplete=\"off\" spellcheck=\"false\"{4}>\n    <button type=\"button\" class=\"ui-secret__toggle\" data-secret-toggle=\"{0}\" aria-label=\"{5}\" data-label-show=\"{5}\" data-label-hide=\"{6}\" aria-pressed=\"false\"><i class=\"fas fa-eye\" aria-hidden=\"true\"></i></button>\n  </div>\n  ",
                    esc(&json!(id.clone())), esc(get(&l, "ffName")), value, placeholder, extra,
                    te("aui_show_secret"), te("aui_hide_secret"));
            } else {
                out += &format!("  <input class=\"ui-input\" id=\"{}\" name=\"{}\" type=\"{}\" value=\"{}\" placeholder=\"{}\"{}>\n  ",
                    esc(&json!(id.clone())), esc(get(&l, "ffName")), esc(&json!(ty)), value, placeholder, extra);
            }
            out += "  ";
            if truthy(get(&l, "ffHelp")) {
                out += &format!("<p class=\"ui-help\" id=\"{}-help\">{}</p>", esc(&json!(id.clone())), esc(get(&l, "ffHelp")));
            }
            out += "\n  ";
            if truthy(err) {
                out += &format!("<p class=\"ui-error-text\" id=\"{}-err\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>{}</span></p>",
                    esc(&json!(id)), esc(err));
            }
            out + "\n</div>\n"
        }
        "loyalty" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let loy = get(&l, "loyalty");
            if !truthy(loy) {
                return format!("\n\n<div class=\"pm-frag\" data-pm-title=\"⭐ {}\"><p class=\"pm-error\">{}</p></div>\n\n",
                    te("loy_title"), te("common_stats_load_failed"));
            }
            let csrf = esc(&json!(or(get(&l, "csrfToken"), "")));
            let points = js_num(loy.get("points"));
            let coin = js_replace(&t("loy_coin_value"), "{value}", &locale_num(loy.get("coinValue"), en));
            let mut out = format!("\n\n<div class=\"pm-frag\" data-pm-title=\"⭐ {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">⭐</div>\n    <div class=\"pm-hero-lbl\">{}</div>\n    <div class=\"pm-hero-num\">{}</div>\n    <div class=\"pm-hero-sub\">{}</div>\n  </div>\n  ",
                te("loy_title"), te("loy_your_points"),
                esc(&json!(locale_num(loy.get("points"), en))), esc(&json!(coin)));
            let vip = get(&l, "vip");
            if truthy(vip) {
                let sub = if truthy(get(vip, "next")) {
                    esc(&json!(js_replace(&t("loy_to_next"), "{value}", &locale_num(vip.get("toNext"), en))))
                } else { te("loy_max_level") };
                out += &format!("\n  <div class=\"pm-row\"><span>👑 VIP {} ({} {})</span><a class=\"pm-chip pm-chip-gold\" href=\"/profile/vip\" data-pm=\"vip\">{} →</a></div>\n  <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"{}\"><i data-pm-w=\"{}\"></i></div>\n  <div class=\"pm-sub\">{}</div>\n  ",
                    if truthy(get(vip, "current")) { esc(get(get(vip, "current"), "name")) } else { te("digit_zero") },
                    te("loy_level"), esc(get(vip, "level")), te("loy_details"),
                    esc(get(vip, "progress")), num_str(clamp_js(js_num(vip.get("progress")), 0.0, 100.0)), sub);
            }
            out += &format!("\n\n  <h3 class=\"pm-h\">🛍️ {}</h3>\n  <ul class=\"pm-list\">\n    ", te("loy_redemption_shop"));
            for (pts, label) in [(100, "loy_item_10"), (500, "loy_item_50"), (1000, "loy_item_100")] {
                let needed = js_replace(&t("loy_points_needed"), "{value}", &pts.to_string());
                out += &format!("\n    <li class=\"pm-item\">\n      <span class=\"pm-item-main\">{}<small>{}</small></span>\n      ",
                    te(label), esc(&json!(needed)));
                if points >= pts as f64 {
                    out += &format!("\n      <form action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n        <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n        <input type=\"hidden\" name=\"points\" value=\"{pts}\">\n        <button type=\"submit\" class=\"pm-btn pm-btn-gold\">{}</button>\n      </form>\n      ", te("loy_redeem"));
                } else {
                    out += &format!("<span class=\"pm-chip\">{}</span>", te("loy_not_enough_points"));
                }
                out += "\n    </li>\n    ";
            }
            let rate = js_replace(&t("loy_convert_rate"), "{min}", &js_str(loy, "minRedeem"));
            out += &format!("\n  </ul>\n\n  <h3 class=\"pm-h\">🔄 {}</h3>\n  <p class=\"pm-sub\">{}</p>\n  ",
                te("loy_custom_convert"), esc(&json!(rate)));
            if points >= js_num(loy.get("minRedeem")) {
                out += &format!("\n  <form class=\"pm-form\" action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n    <input class=\"pm-input\" type=\"number\" name=\"points\" inputmode=\"numeric\" placeholder=\"{}\" min=\"{}\" max=\"{}\" required>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">🔄 {}</button>\n  </form>\n  ",
                    te("loy_convert_placeholder"), esc(get(loy, "minRedeem")),
                    esc(get(loy, "points")), te("loy_convert_button"));
            } else {
                let msg = js_replace(&t("loy_min_required"), "{min}", &js_str(loy, "minRedeem"));
                out += &format!("<p class=\"pm-note-card\">{}</p>", esc(&json!(msg)));
            }
            out += &format!("\n\n  <h3 class=\"pm-h\">📜 {}</h3>\n  ", te("loy_history"));
            let history = get(loy, "history").as_array().cloned().unwrap_or_default();
            if !history.is_empty() {
                out += "\n  <ul class=\"pm-list\">\n    ";
                for h in &history {
                    let pos = js_num(h.get("points")) >= 0.0;
                    let reason = if get(h, "reason").as_str() == Some("earn") {
                        format!("🎮 {}", t("loy_earned"))
                    } else { format!("🔄 {}", t("loy_converted")) };
                    out += &format!("\n    <li class=\"pm-item\">\n      <span class=\"pm-item-main\">{}<small>{}</small></span>\n      <strong class=\"{}\">{}{}</strong>\n    </li>\n    ",
                        esc(&json!(reason)), esc(&json!(locale_day(h.get("created_at"), en))),
                        if pos { "pm-pos" } else { "pm-neg" }, if pos { "+" } else { "" },
                        esc(get(h, "points")));
                }
                out += "\n  </ul>\n  ";
            } else {
                out += &format!("<p class=\"pm-empty\">{}</p>", te("loy_no_history"));
            }
            out + "\n</div>\n\n"
        }
        "sms-health" => {
            let health = get(&l, "health");
            let codes = get(health, "codes").as_array().cloned().unwrap_or_default();
            let phones = get(health, "phones").as_array().cloned().unwrap_or_default();
            let missed = get(health, "missed").as_array().cloned().unwrap_or_default();
            let mut out = format!("\n<section class=\"ui-card smsd-card smsh\">\n  <h2>{}</h2>\n  <p class=\"u-small u-text-2\">{}</p>\n\n  ",
                te("smsh_title"), te("smsh_live"));
            for c in &codes {
                let state = js_str(c, "state");
                let vars = json!({"time": dhaka_when(get(c, "expiresAt")), "n": c.get("attempts").cloned().unwrap_or(Value::Null), "at": dhaka_when(get(c, "tryAt"))});
                out += &format!("\n  <article class=\"smsd-item smsh-code\" data-code-state=\"{}\">\n    <header class=\"u-row smsd-head\"><strong>{}</strong><span class=\"ui-badge ui-badge--sm ui-badge--{}\">{}</span></header>\n    <p class=\"u-small\">{}</p>\n  </article>\n  ",
                    esc(get(c, "state")), esc(get(c, "name")),
                    if state == "waiting" { "info" } else { "danger" },
                    te(&format!("smsh_code_{state}")),
                    esc(&json!(fill(&t, &format!("smsh_code_{state}_fix"), &vars))));
            }
            out += "\n  ";
            if truthy(get(health, "unknownCodeAt")) {
                let vars = json!({"at": dhaka_when(get(health, "unknownCodeAt"))});
                out += &format!("<p class=\"u-danger u-small\">{}</p>", esc(&json!(fill(&t, "smsh_code_unknown", &vars))));
            }
            out += "\n\n  ";
            if phones.is_empty() && codes.is_empty() {
                out += &format!("<p class=\"u-text-2\">{}</p>", te("smsh_none"));
            }
            out += "\n  ";
            for p in &phones {
                let ready = truthy(get(p, "ready"));
                let mut meta: Vec<String> = Vec::new();
                if truthy(get(p, "model")) { meta.push(text(get(p, "model"))); }
                if truthy(get(p, "android")) { meta.push(format!("Android {}", text(get(p, "android")))); }
                if truthy(get(p, "version")) { meta.push(format!("App {}", text(get(p, "version")))); }
                if truthy(get(p, "seen")) { meta.push(format!("{}: {}", t("smsd_last_seen"), dhaka_when(get(p, "seen")))); }
                out += &format!("\n  <article class=\"smsd-item smsh-phone\" data-phone=\"{}\">\n    <header class=\"u-row smsd-head\"><strong>{}</strong>\n      <span class=\"ui-badge ui-badge--sm ui-badge--{}\">{}</span></header>\n    <p class=\"u-small u-text-2\">{}</p>\n    ",
                    esc(get(p, "id")), esc(get(p, "name")),
                    if ready { "success" } else { "danger" },
                    if ready { te("smsh_ready") } else {
                        esc(&json!(fill(&t, "smsh_left", &json!({"n": p.get("left").cloned().unwrap_or(Value::Null)}))))
                    },
                    esc(&json!(meta.join(" · "))));
                let mut groups: Vec<(String, Vec<Value>)> = vec![(String::new(),
                    get(p, "steps").as_array().cloned().unwrap_or_default())];
                for n in get(p, "numbers").as_array().cloned().unwrap_or_default() {
                    let title = format!("{} · {} · {}",
                        provider_name(get(&n, "provider")).unwrap_or("undefined"),
                        js_str(&n, "number"), t(&format!("account_type_{}", js_str(&n, "type"))));
                    groups.push((title, get(&n, "steps").as_array().cloned().unwrap_or_default()));
                }
                for (title, steps) in &groups {
                    out += "\n    ";
                    if !title.is_empty() {
                        out += &format!("<h3 class=\"smsh-num\">{}</h3>", esc(&json!(title)));
                    }
                    out += "\n    ";
                    let todo: Vec<&Value> = ["bad", "warn", "look"].iter()
                        .flat_map(|st| steps.iter().filter(move |s| get(s, "state").as_str() == Some(st)))
                        .collect();
                    if !todo.is_empty() {
                        out += "\n    <ul class=\"smsh-list\">";
                        for s in &todo {
                            let state = js_str(s, "state");
                            let key = js_str(s, "key");
                            let mark = match state.as_str() { "ok" => "✓", "bad" => "✗", "warn" => "!", _ => "?" };
                            out += &format!("\n      <li class=\"is-{}\" data-step=\"{}\"><i aria-hidden=\"true\">{mark}</i><div><b>{}</b><span>{}</span></div></li>\n    ",
                                esc(get(s, "state")), esc(get(s, "key")),
                                esc(&json!(fill(&t, &format!("smsh_{key}_no"), get(s, "vars")))),
                                esc(&json!(fill(&t, &format!("smsh_{key}_fix"), get(s, "vars")))));
                        }
                        out += "</ul>\n    ";
                    }
                    out += "\n    ";
                    let done: Vec<&Value> = steps.iter().filter(|s| get(s, "state").as_str() == Some("ok")).collect();
                    if !done.is_empty() {
                        out += "<p class=\"smsh-done\">";
                        for s in &done {
                            out += &format!("<span data-step=\"{}\">✓ {}</span>",
                                esc(get(s, "key")), te(&format!("smsh_{}", js_str(s, "key"))));
                        }
                        out += "</p>";
                    }
                    out += "\n    ";
                }
                out += "\n  </article>\n  ";
            }
            out += &format!("\n</section>\n\n<section class=\"ui-card smsd-card smsh\">\n  <h2>{}</h2>\n  ", te("smsh_missed"));
            if missed.is_empty() {
                out += &format!("<p class=\"u-text-2\">{}</p>", te("smsh_missed_none"));
            }
            out += "\n  ";
            for (i, m) in missed.iter().enumerate() {
                out += "\n  ";
                if i == 5 {
                    let vars = json!({"n": missed.len() - 5});
                    out += &format!("<details class=\"smsd-more smsh-more\"><summary>{}</summary><div class=\"smsd-list\">",
                        esc(&json!(fill(&t, "smsh_more", &vars))));
                }
                let pending = get(m, "status").as_str() == Some("pending");
                out += &format!("\n  <article class=\"smsd-item\" data-missed=\"{0}\">\n    <header class=\"u-row smsd-head\"><strong>#{0} · {1} · ৳{2}</strong>\n      <span class=\"ui-badge ui-badge--sm ui-badge--{3}\">{4}</span></header>\n    <p class=\"u-small u-text-2\">{5} · {6}</p>\n    <ul class=\"smsh-why\">",
                    esc(get(m, "id")), provider_name(get(m, "method")).unwrap_or(""),
                    esc(&json!(locale_num(m.get("amount"), true))),
                    if pending { "warning" } else { "neutral" },
                    te(if pending { "smsh_st_pending" } else { "smsh_st_hand" }),
                    esc(get(m, "username")), dhaka_when(get(m, "at")));
                for k in get(m, "reasons").as_array().cloned().unwrap_or_default() {
                    out += &format!("<li>{}</li>", te(&format!("smsr_{}", text(&k))));
                }
                out += "</ul>\n  </article>\n  ";
            }
            out += "\n  ";
            if missed.len() > 5 { out += "</div></details>"; }
            out + "\n</section>\n"
        }
        "home-features" => {
            let mut out = format!("<!-- ===== Why Choose Us + Trust (compact; footer লোগোর নিচে, লাইসেন্স ব্যাজের উপরে) ===== -->\n<style nonce=\"{}\">\n{}",
                esc(get(&l, "cspNonce")), FEATURES_CSS);
            out += &format!("</style>\n<div class=\"why-us-section\">\n  <div class=\"why-us-heading\">\n    <h2>{}</h2>\n    <p>{}</p>\n  </div>\n  <div class=\"why-us-grid\">\n",
                te("why_bet420_title"), te("why_bet420_subtitle"));
            for (icon, a, b) in [("fa-bolt", "feature_fast_withdraw", "feature_fast_withdraw_desc"),
                                 ("fa-chart-line", "feature_live_prediction", "feature_live_prediction_desc"),
                                 ("fa-headset", "feature_support", "feature_support_desc"),
                                 ("fa-gift", "feature_bonus", "feature_bonus_desc")] {
                out += &format!("    <div class=\"why-us-card\">\n      <div class=\"why-us-icon\"><i class=\"fas {icon}\"></i></div>\n      <div><h3>{}</h3><p>{}</p></div>\n    </div>\n", te(a), te(b));
            }
            out += "  </div>\n  <div class=\"trust-badges-grid\">\n";
            for (icon, label, sub) in [("fa-shield-halved", te("trust_secure_payment"), te("trust_ssl")),
                                       ("fa-headset", te("feature_support"), te("trust_always_here")),
                                       ("fa-certificate", te("trust_licensed"), "Curacao Licensed".to_string()),
                                       ("fa-bolt", te("feature_fast_withdraw"), te("trust_within_5_min"))] {
                out += &format!("    <div class=\"trust-badge-item\">\n      <i class=\"fas {icon}\"></i>\n      <div><div class=\"label\">{label}</div><div class=\"sub\">{sub}</div></div>\n    </div>\n");
            }
            out + "  </div>\n</div>\n"
        }
        "cards" => {
            let csrf = esc(&json!(or(get(&l, "csrfToken"), "")));
            let wallet_list = |list: &Value, icon: &str, empty_key: &str| -> String {
                let items = list.as_array().cloned().unwrap_or_default();
                if items.is_empty() {
                    return format!("\n  <p class=\"pm-empty\">{}</p>\n", te(empty_key));
                }
                let mut out = "\n  \n  <ul class=\"pm-list\">\n    ".to_string();
                for c in &items {
                    let lg = wallet_logo(get(c, "bank_name"));
                    out += &format!("\n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\">{}</span>\n      <span class=\"pm-item-main\">{}<small>{}</small></span>\n      <details class=\"pm-del\">\n        <summary class=\"pm-btn pm-btn-danger\" aria-label=\"{3}\"><i class=\"far fa-trash-can\" aria-hidden=\"true\"></i></summary>\n        <form class=\"pm-del-form\" action=\"/profile/cards/delete/{4}\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n          <input type=\"hidden\" name=\"_csrf\" value=\"{5}\">\n          <span>{6}</span>\n          <button type=\"submit\" class=\"pm-btn pm-btn-danger\">{3}</button>\n        </form>\n      </details>\n    </li>\n    ",
                        if lg.is_empty() { format!("<i class=\"{icon}\"></i>") }
                        else { format!("<img class=\"pm-wlogo\" src=\"/images/{lg}.png\" alt=\"\">") },
                        esc(get(c, "bank_name")), esc(get(c, "account_number")),
                        te("delete_label"), esc(get(c, "id")), csrf, te("cw_are_you_sure"));
                }
                out + "\n  </ul>\n  \n"
            };
            let count = |v: &Value| -> String {
                if let Some(a) = v.as_array() { a.len().to_string() }
                else if truthy(v) { String::new() } else { "0".into() }
            };
            let mut out = format!("\n\n<div class=\"pm-frag\" data-pm-title=\"💳 {}\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  ", te("cw_title"));
            if truthy(get(&l, "loadError")) {
                out += &format!("\n  <p class=\"pm-error\" role=\"alert\">{}</p>\n  ", te("common_cards_load_failed"));
            } else {
                out += &format!("\n  <div class=\"pm-tabs\" role=\"tablist\">\n    <button type=\"button\" role=\"tab\" class=\"pm-on\" aria-selected=\"true\" data-pm-tab=\"list\">{}</button>\n    <button type=\"button\" role=\"tab\" aria-selected=\"false\" data-pm-tab=\"add\">{}</button>\n  </div>\n\n  <div data-pm-panel=\"list\">\n    <h3 class=\"pm-h\">{} {}</h3>\n    ",
                    te("cw_title"), te("cw_add_new"), te("cw_ewallet_count"), count(get(&l, "cards")));
                out += &wallet_list(get(&l, "cards"), "fas fa-wallet", "cw_empty_ewallet");
                out += &format!("\n    <h3 class=\"pm-h\">{} {}</h3>\n    ",
                    te("cw_crypto_count"), count(get(&l, "cryptoCards")));
                out += &wallet_list(get(&l, "cryptoCards"), "fab fa-bitcoin", "cw_empty_wallets");
                out += &format!("\n  </div>\n\n  <div data-pm-panel=\"add\" hidden>\n    <h3 class=\"pm-h\">{}</h3>\n    <form class=\"pm-form\" action=\"/profile/cards/add\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n      <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n      <input type=\"hidden\" name=\"wallet_kind\" value=\"ewallet\">\n      <label class=\"pm-label\" for=\"pmWalletE\">{}</label>\n      <select class=\"pm-input\" id=\"pmWalletE\" name=\"bank_name\" required>\n        <option value=\"\" disabled selected>{}</option>\n        <option value=\"bKash\">bKash</option>\n        <option value=\"Nagad\">Nagad</option>\n        <option value=\"Rocket\">Rocket</option>\n        <option value=\"Upay\">Upay</option>\n        <option value=\"Bank Account\">{}</option>\n      </select>\n      <label class=\"pm-label\" for=\"pmAccE\">{}</label>\n      <input class=\"pm-input\" id=\"pmAccE\" type=\"text\" name=\"account_number\" placeholder=\"{}\" required>\n      <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n    </form>\n\n    <h3 class=\"pm-h\">{}</h3>\n    <form class=\"pm-form\" action=\"/profile/cards/add\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n      <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n      <input type=\"hidden\" name=\"wallet_kind\" value=\"crypto\">\n      <label class=\"pm-label\" for=\"pmWalletC\">{}</label>\n      <select class=\"pm-input\" id=\"pmWalletC\" name=\"bank_name\" required>\n        <option value=\"USDT (TRC20)\">USDT (TRC20)</option>\n        <option value=\"USDT (BEP20)\">USDT (BEP20)</option>\n        <option value=\"Bitcoin\">Bitcoin</option>\n      </select>\n      <label class=\"pm-label\" for=\"pmAccC\">{}</label>\n      <input class=\"pm-input\" id=\"pmAccC\" type=\"text\" name=\"account_number\" placeholder=\"{}\" required>\n      <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">{}</button>\n    </form>\n  </div>\n  ",
                    te("cw_ewallet"), te("cw_wallet_type"), te("cw_select_ewallet"),
                    te("ui_bank_account"), te("cw_account_label"), te("cw_account_placeholder"),
                    te("cw_confirm_wallet"), te("cw_crypto"), te("cw_wallet_type"),
                    te("cw_account_label"), te("cw_account_placeholder"), te("cw_confirm_wallet"));
            }
            out + "\n</div>\n"
        }

        "load-error" => {
            if !truthy(get(&l, "loadError")) { return String::new(); }
            let eh = |k: &str| crate::admin_ui::escape_html(&json!(t(k)));
            let html = format!("{} <u>{}</u>{}", eh("admin_load_error_part1"), eh("admin_load_error_part2"), eh("admin_load_error_part3"));
            let inner = json!({"errTitle": t("aui_error_title"), "errHtml": html, "errRetry": true});
            render(root, "error-state", &inner.to_string(), lang, stamp) + "\n"
        }
        "kpi-card" => {
            let fmt = or(get(&l, "kpiFormat"), "int");
            let val = { let n = js_num(l.get("kpiValue")); if n.is_nan() || n == 0.0 { 0.0 } else { n } };
            let display = match fmt.as_str() {
                "money" => text(&crate::admin_ui::call(&json!({"op":"formatMoney","args":[val]}))),
                "pct" => format!("{}%", text(&crate::admin_ui::call(&json!({"op":"formatNumber","args":[val,1]})))),
                _ => text(&crate::admin_ui::call(&json!({"op":"formatNumber","args":[val,0]}))),
            };
            let delta = match l.get("kpiDelta") { None | Some(Value::Null) => None,
                Some(v) => { let n = js_num(Some(v)); if n.is_finite() { Some(n) } else { None } } };
            let (mut dcls, mut arrow) = ("flat", "→");
            if let Some(d) = delta { if d.abs() >= 0.05 {
                let good = if truthy(get(&l, "kpiDeltaInvert")) { d < 0.0 } else { d > 0.0 };
                dcls = if good { "up" } else { "down" }; arrow = if d > 0.0 { "↑" } else { "↓" };
            } }
            let mut out = format!("<div class=\"ui-card ui-kpi{}\">\n  <div class=\"ui-kpi__top\">\n    <span class=\"ui-kpi__label\">{}</span>\n    ",
                if truthy(get(&l, "kpiHero")) { " ui-card--hero ui-kpi--hero" } else { "" }, esc(get(&l, "kpiLabel")));
            if truthy(get(&l, "kpiIcon")) {
                out += &format!("<span class=\"ui-kpi__icon{}\" aria-hidden=\"true\"><i class=\"fas {}\"></i></span>",
                    if truthy(get(&l, "kpiIconTone")) { format!(" ui-kpi__icon--{}", text(get(&l, "kpiIconTone"))) } else { String::new() },
                    esc(get(&l, "kpiIcon")));
            }
            out += &format!("\n  </div>\n  <div class=\"ui-kpi__value\" data-countup=\"{}\" data-countup-format=\"{}\">{}</div>\n  <div class=\"ui-kpi__meta\">\n    ",
                esc(&json!(val)), esc(&json!(fmt)), esc(&json!(display)));
            if let Some(d) = delta {
                out += &format!("<span class=\"ui-kpi__delta ui-kpi__delta--{dcls}\"><span aria-hidden=\"true\">{arrow}</span> {}%<span class=\"sr-only\"> {}</span></span><span>{}</span>",
                    esc(&crate::admin_ui::call(&json!({"op":"formatNumber","args":[d.abs(),1]}))),
                    te(if d >= 0.0 { "aui_delta_up" } else { "aui_delta_down" }), te("aui_vs_yesterday"));
            }
            out += "\n    ";
            if truthy(get(&l, "kpiSub")) { out += &format!("<span>{}</span>", esc(get(&l, "kpiSub"))); }
            out += "\n  </div>\n  ";
            let spark = get(&l, "kpiSpark");
            if truthy(spark) && spark.as_array().is_some_and(|a| a.len() > 1) {
                let inner = json!({"sparkPoints": spark, "sparkLabel": format!("{}: {}", t("aui_spark_7d"), text(get(&l, "kpiLabel"))), "sparkTrend": "brand"});
                out += &format!("<div class=\"ui-kpi__spark\">{}</div>", render(root, "sparkline", &inner.to_string(), lang, stamp));
            }
            out += "\n  ";
            if truthy(get(&l, "kpiHref")) {
                out += &format!("<a class=\"ui-kpi__link\" href=\"{}\" aria-label=\"{}\"></a>", esc(get(&l, "kpiHref")), esc(get(&l, "kpiLabel")));
            }
            out + "\n</div>\n"
        }
        "auth-shell" => {
            let v = esc(&json!(or(get(&l, "assetVersion"), "dev")));
            if get(&l, "part").as_str() == Some("open") {
                let mut out = format!("<!DOCTYPE html>\n<html lang=\"{}\" data-theme=\"dark\">\n<head>\n    <meta charset=\"UTF-8\">\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0, viewport-fit=cover\">\n    <meta name=\"robots\" content=\"noindex, nofollow\">\n    <title>{}</title>\n    <script src=\"/js/admin-theme-init.js?v={v}\"></script>\n    <link rel=\"preload\" href=\"/fonts/admin/inter-latin-400-normal.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n    <link rel=\"preload\" href=\"/fonts/admin/hind-siliguri-bengali-400-normal.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n    <link rel=\"stylesheet\" href=\"/css/admin-tokens.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/fonts/fontawesome/css/all.min.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/css/admin-ui.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/css/admin-layout.css?v={v}\">\n    <meta name=\"theme-color\" content=\"rgb(7, 10, 15)\">\n    <meta name=\"csrf-token\" content=\"{}\">\n    <meta name=\"ui-confirm-ok\" content=\"{}\">\n    <meta name=\"ui-confirm-cancel\" content=\"{}\">\n    <script src=\"/js/csrf-inject.js?v={v}\"></script>\n    <script src=\"/js/ui-hooks.js\" defer></script>\n</head>\n<body class=\"adm-root adm-auth\">\n  <main class=\"adm-auth__wrap{}\">\n    <div class=\"adm-auth__brand\">\n      <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"adm-auth__logo\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"Bet420\" decoding=\"async\"></picture>\n    </div>\n    <section class=\"ui-card adm-auth__card\" aria-labelledby=\"authHeading\">\n      <div class=\"adm-auth__head\">\n        ",
                    if get(&l, "lang").as_str() == Some("en") { "en" } else { "bn" },
                    esc(get(&l, "authTitle")), esc(&json!(or(get(&l, "csrfToken"), ""))),
                    te("ui_confirm_ok"), te("ui_confirm_cancel"),
                    if truthy(get(&l, "authWide")) { " adm-auth__wrap--wide" } else { "" });
                if truthy(get(&l, "authIcon")) {
                    out += &format!("<span class=\"adm-auth__icon{}\" aria-hidden=\"true\"><i class=\"fas {}\"></i></span>",
                        if truthy(get(&l, "authTone")) { format!(" adm-auth__icon--{}", text(get(&l, "authTone"))) } else { String::new() },
                        esc(get(&l, "authIcon")));
                }
                out += &format!("\n        <h1 class=\"adm-auth__title\" id=\"authHeading\">{}</h1>\n        ", esc(get(&l, "authHeading")));
                if truthy(get(&l, "authText")) { out += &format!("<p class=\"adm-auth__text\">{}</p>", esc(get(&l, "authText"))); }
                out + "\n      </div>\n"
            } else {
                let year = ymd_hms(now_ms() as i64).0;
                let mut out = format!("    </section>\n    <p class=\"adm-auth__foot\">© {year} Bet420 · {}</p>\n  </main>\n  <script src=\"/js/admin-ui.js?v={v}\"></script>\n", te("aau_rights"));
                if let Some(a) = get(&l, "authScripts").as_array() {
                    for src in a { out += &format!("  <script src=\"{}\"></script>\n", esc(src)); }
                }
                out + "</body>\n</html>\n"
            }
        }
        "topbar" => {
            let crumbs: Vec<Value> = match get(&l, "adminCrumbs").as_array() {
                Some(a) if !a.is_empty() => a.clone(),
                _ => vec![json!({"label": or(get(&l, "pageTitleFallback"), &t("ahd_admin"))})],
            };
            let uname = { let u = get(get(&l, "user"), "username"); if truthy(u) { text(u) } else { "Admin".into() } };
            let can_health = get(&l, "__canHealth") != &json!(false);
            let mut out = format!("<header class=\"adm-topbar\" id=\"adminTopbar\">\n  <button type=\"button\" class=\"adm-iconbtn adm-topbar__menu\" data-admin-nav=\"toggle-sidebar\" aria-label=\"{}\" aria-controls=\"adminSidebar\" aria-expanded=\"false\"><i class=\"fas fa-bars\" aria-hidden=\"true\"></i></button>\n  <nav class=\"adm-crumbs\" aria-label=\"{}\">\n    <ol>\n            ",
                te("admin_ui_open_menu"), te("ash_breadcrumb"));
            let n = crumbs.len();
            for (i, c) in crumbs.iter().enumerate() {
                let last = i + 1 == n;
                out += &format!("<li{}>", if last { " aria-current=\"page\"" } else { "" });
                if truthy(get(c, "href")) && !last {
                    out += &format!("<a href=\"{}\">{}</a>", esc(get(c, "href")), esc(get(c, "label")));
                } else { out += &esc(get(c, "label")); }
                out += "</li>\n            ";
            }
            out.truncate(out.len() - 2);
            out += &format!("</ol>\n  </nav>\n  <div class=\"adm-topbar__actions\">\n    <button type=\"button\" class=\"adm-iconbtn\" data-palette-open aria-label=\"{0}\" title=\"{0} (Ctrl+K)\"><i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i><kbd class=\"adm-kbd u-hide-mobile\">Ctrl K</kbd></button>\n\n    <button type=\"button\" class=\"adm-iconbtn\" id=\"adminBell\" data-ui-menu-toggle=\"adminFeed\" aria-haspopup=\"true\" aria-expanded=\"false\" aria-controls=\"adminFeed\" aria-label=\"{1}\" title=\"{1}\"><i class=\"fas fa-bell\" aria-hidden=\"true\"></i><span class=\"adm-badge\" id=\"adminBellBadge\"></span></button>\n    <div class=\"ui-menu adm-feed\" id=\"adminFeed\" role=\"region\" aria-label=\"{1}\" aria-live=\"polite\">\n      <div class=\"adm-feed__head\"><span>{2}</span></div>\n      <div id=\"adminFeedList\"><p class=\"adm-feed__empty\">{3}</p></div>\n    </div>\n\n        ",
                te("ash_search_label"), te("ash_notifications"), te("ash_recent_events"), te("aui_loading"));
            if can_health {
                out += &format!("<a class=\"adm-iconbtn\" id=\"adminStatus\" href=\"/admin/system-diagnostics\" aria-label=\"{}: {}\" title=\"{}\"><span class=\"adm-statusdot\" id=\"adminStatusDot\" aria-hidden=\"true\"></span></a>\n    ",
                    te("ash_system_status"), te("ash_status_unknown"), te("ash_system_status"));
            } else {
                out += &format!("<span class=\"adm-iconbtn\" id=\"adminStatus\" role=\"img\" aria-label=\"{}: {}\" title=\"{}\"><span class=\"adm-statusdot\" id=\"adminStatusDot\" aria-hidden=\"true\"></span></span>\n    ",
                    te("ash_system_status"), te("ash_status_unknown"), te("ash_system_status"));
            }
            let initials = crate::admin_ui::call(&json!({"op":"initials","args":[uname]}));
            out += &format!("\n    <button type=\"button\" class=\"adm-iconbtn adm-avatar-btn\" data-ui-menu-toggle=\"admTopMenu\" aria-haspopup=\"menu\" aria-expanded=\"false\" aria-controls=\"admTopMenu\" aria-label=\"{}\"><span class=\"ui-avatar\" aria-hidden=\"true\">{}</span></button>\n    ",
                te("ash_account_menu"), esc(&initials));
            let mut inner = l.clone();
            if let Some(o) = inner.as_object_mut() { o.insert("menuId".into(), json!("admTopMenu")); }
            out += &render(root, "account-menu", &inner.to_string(), lang, stamp);
            out + "\n  </div>\n</header>\n"
        }

        "admin-logout-confirm" => {
            let mut out = auth_shell(root, &l, lang, stamp, json!({"part":"open","authTitle":t("admin_logout_confirm_title"),"authIcon":"fa-right-from-bracket","authTone":"danger","authHeading":t("admin_logout_confirm_title"),"authText":t("admin_logout_confirm_body")}));
            out += &format!("\n\n      <form method=\"POST\" action=\"/admin/logout\" class=\"adm-auth__form\">\n        <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--block ui-btn--lg\">{}</button>\n      </form>\n      <a href=\"/admin\" class=\"ui-btn ui-btn--ghost ui-btn--block\">{}</a>\n\n",
                esc(&json!(or(get(&l,"csrfToken"),""))), te("admin_logout_confirm_button"), te("common_cancel"));
            out + &auth_shell(root, &l, lang, stamp, json!({"part":"close"})) + "\n"
        }
        "admin-2fa-confirm" => {
            let mut out = auth_shell(root, &l, lang, stamp, json!({"part":"open","authTitle":t("admin_2fa_confirm_title"),"authIcon":"fa-shield-halved","authHeading":t("admin_2fa_confirm_title"),"authText":t("admin_2fa_confirm_text")}));
            out += "\n\n      ";
            if truthy(get(&l,"error")) { out += &format!("\n      <div class=\"ui-alert ui-alert--danger u-mb-0\" role=\"alert\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>{}</span></div>\n      ", esc(get(&l,"error"))); }
            out += &format!("\n\n      <form action=\"/admin/2fa/confirm\" method=\"POST\" class=\"adm-auth__form\">\n        <input type=\"hidden\" name=\"next\" value=\"{0}\">\n        <div class=\"ui-field\">\n          <label class=\"ui-label u-center\" for=\"stepupCode\">{1}</label>\n          <input id=\"stepupCode\" class=\"ui-input adm-auth__otp\" type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" maxlength=\"11\"\n                 autocomplete=\"one-time-code\" autofocus required placeholder=\"······\">\n        </div>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\" data-ui-busy>\n          <i class=\"fas fa-check\" aria-hidden=\"true\"></i><span>{2}</span>\n        </button>\n      </form>\n\n      <a href=\"{0}\" class=\"adm-auth__link\">{3}</a>\n\n",
                esc(get(&l,"next")), te("admin_2fa_stepup_label"), te("admin_btn_verify"), te("admin_2fa_confirm_back"));
            out + &auth_shell(root, &l, lang, stamp, json!({"part":"close","authScripts":[]})) + "\n"
        }
        "admin-2fa-backup-codes" => {
            let mut out = auth_shell(root, &l, lang, stamp, json!({"part":"open","authTitle":t("admin_title_backup_codes"),"authIcon":"fa-check","authTone":"success","authHeading":t("admin_2fa_enabled_heading"),"authText":t("admin_2fa_backup_intro")}));
            out += &format!("\n\n      <div class=\"ui-alert ui-alert--warning u-mb-0\"><i class=\"fas fa-triangle-exclamation\" aria-hidden=\"true\"></i>\n        <span>{} <b>{}</b> {}</span></div>\n\n      <ul class=\"adm-auth__codes\">\n        ",
                te("admin_2fa_each_code"), te("admin_2fa_only_once"), te("admin_2fa_codes_warning"));
            if let Some(a) = get(&l,"codes").as_array() { for c in a { out += &format!("<li>{}</li>", esc(c)); } }
            let safe = crate::admin_ui::call(&json!({"op":"jsonScriptSafe","args":[{"codes":get(&l,"codes"),"copied":t("aui_js_copied"),"copyAll":t("admin_2fa_copy_all")}]}));
            out += &format!("\n      </ul>\n\n      <button type=\"button\" class=\"ui-btn ui-btn--secondary ui-btn--block\" data-copy-all id=\"copyBtn\">\n        <i class=\"fas fa-copy\" aria-hidden=\"true\"></i><span>{}</span>\n      </button>\n\n      <form method=\"POST\" action=\"/admin/2fa/backup-codes/acknowledge\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\">{}</button>\n      </form>\n\n      <script type=\"application/json\" id=\"admin-2fa-backup-codesConfig\">{}</script>\n\n",
                te("admin_2fa_copy_all"), te("admin_2fa_saved_ack"), safe.as_str().unwrap_or(""));
            out + &auth_shell(root, &l, lang, stamp, json!({"part":"close","authScripts":["/js/views/admin-2fa-backup-codes.js"]})) + "\n"
        }
        "agent-login" | "agent-user-login" => {
            let agent = name == "agent-login";
            let (title, icon, heading, action, uid) = if agent {
                ("agent_login_title", "fa-user-tie", "agent_login_heading", format!("/ag/{}/login", esc(get(&l,"code"))), "ag")
            } else {
                ("agent_user_login_title", "fa-dice", "agent_user_login_heading", format!("/p/{}/login", esc(get(&l,"code"))), "pu")
            };
            let mut out = auth_shell(root, &l, lang, stamp, json!({"part":"open","authTitle":t(title),"authIcon":icon,"authHeading":t(heading),"authText":t("agent_login_sub")}));
            out += "\n\n      ";
            if truthy(get(&l,"error")) { out += &format!("\n      <div class=\"ui-alert ui-alert--danger u-mb-0\" role=\"alert\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>{}</span></div>\n      ", esc(get(&l,"error"))); }
            out += &format!("\n\n      <form action=\"{action}\" method=\"POST\" class=\"adm-auth__form\">\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"{uid}User\">{}</label>\n          <div class=\"adm-auth__input-icon\">\n            <i class=\"fas fa-user\" aria-hidden=\"true\"></i>\n            <input id=\"{uid}User\" class=\"ui-input\" type=\"text\" name=\"username\" autocapitalize=\"none\" autocorrect=\"off\" spellcheck=\"false\"\n                   autocomplete=\"username\" required maxlength=\"20\" value=\"{}\">\n          </div>\n        </div>\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"{uid}Pass\">{}</label>\n          <div class=\"adm-auth__input-icon\">\n            <i class=\"fas fa-lock\" aria-hidden=\"true\"></i>\n            <input id=\"{uid}Pass\" class=\"ui-input\" type=\"password\" name=\"password\" autocomplete=\"current-password\" required>\n          </div>\n        </div>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\">{}</button>\n      </form>\n\n",
                te("agent_col_username"), esc(get(&l,"username")), te("agent_col_password"), te("agent_login_btn"));
            out + &auth_shell(root, &l, lang, stamp, json!({"part":"close"})) + "\n"
        }
        "agent-2fa" => {
            let setup = get(&l,"setup");
            let mut out = auth_shell(root, &l, lang, stamp, json!({"part":"open","authTitle":t("agent_2fa_title"),"authIcon":"fa-shield-halved","authHeading":t("agent_2fa_title"),"authText":t(if truthy(setup){"agent_2fa_setup_text"}else{"agent_2fa_text"})}));
            out += "\n\n      ";
            if truthy(get(&l,"error")) { out += &format!("\n      <div class=\"ui-alert ui-alert--danger u-mb-0\" role=\"alert\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>{}</span></div>\n      ", esc(get(&l,"error"))); }
            out += "\n\n      ";
            if truthy(setup) {
                out += &format!("\n      <p class=\"adm-auth__text u-center\">{}</p>\n      <div class=\"adm-auth__qr\"><img alt=\"{}\" width=\"192\" height=\"192\" src=\"{}\"></div>\n      <div class=\"adm-auth__secret\"><span class=\"u-small u-text-2\">{}</span><code data-totp-secret>{}</code></div>\n      ",
                    te("admin_2fa_step1"), te("admin_2fa_qr_alt"), esc(get(setup,"qrDataUrl")), te("admin_2fa_manual_key"), esc(get(setup,"base32")));
            }
            out += &format!("\n\n      <form action=\"/ag/{0}/2fa\" method=\"POST\" class=\"adm-auth__form\">\n        <label class=\"ui-label u-center\" for=\"agToken\">{1}</label>\n        <input id=\"agToken\" class=\"ui-input adm-auth__otp\" type=\"text\" name=\"token\" maxlength=\"6\" inputmode=\"numeric\" pattern=\"[0-9]*\" required autofocus\n               autocomplete=\"one-time-code\" placeholder=\"······\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\" data-ui-busy>{2}</button>\n      </form>\n\n      <a href=\"/ag/{0}\" class=\"adm-auth__link\">{3}</a>\n\n",
                esc(get(&l,"code")), te(if truthy(setup){"admin_2fa_step2"}else{"agent_2fa_code_label"}), te("admin_btn_verify"), te("admin_2fa_confirm_back"));
            out + &auth_shell(root, &l, lang, stamp, json!({"part":"close"})) + "\n"
        }

        "head" => {
            let path = { let p = get(&l,"currentPath"); if truthy(p) { text(p) } else { or(get(&l,"originalUrl"),"") } };
            let private = ["/admin","/profile","/payment","/extra","/settings","/wallet","/transactions"].iter().any(|p| path.starts_with(p));
            let noindex = match l.get("noindex") { Some(v) => truthy(v), None => private };
            let flash = crate::admin_ui::call(&json!({"op":"jsonScriptSafe","args":[{"success": if truthy(get(&l,"success")) { get(&l,"success").clone() } else { json!([]) }, "error": if truthy(get(&l,"error")) { get(&l,"error").clone() } else { json!([]) }}]}));
            HEAD_TEMPLATE
                .replace("\u{1}lang\u{2}", &esc(&json!(or(get(&l,"lang"),"bn"))))
                .replace("\u{1}title\u{2}", &esc(&json!(or(get(&l,"title"), &t("head_default_title")))))
                .replace("\u{1}ok\u{2}", &te("ui_confirm_ok"))
                .replace("\u{1}cancel\u{2}", &te("ui_confirm_cancel"))
                .replace("\u{1}desc\u{2}", &esc(&json!(or(get(&l,"description"), &t("head_default_description")))))
                .replace("\u{1}kw\u{2}", &esc(&json!(or(get(&l,"keywords"), &t("head_default_keywords")))))
                .replace("\u{1}noindex\u{2}", if noindex { "  \n  <meta name=\"robots\" content=\"noindex, nofollow\">\n  \n" } else { "  \n" })
                .replace("\u{1}canon\u{2}", &esc(&json!(format!("{}{}", or(get(&l,"baseUrl"),""), or(get(&l,"canonicalPath"),"")))))
                .replace("\u{1}base\u{2}", &esc(&json!(or(get(&l,"baseUrl"),""))))
                .replace("\u{1}locale\u{2}", if get(&l,"lang").as_str()==Some("en") { "en_US" } else { "bn_BD" })
                .replace("\u{1}nonce\u{2}", &esc(get(&l,"cspNonce")))
                .replace("\u{1}csrf\u{2}", &esc(&json!(or(get(&l,"csrfToken"),""))))
                .replace("\u{1}auth\u{2}", if truthy(get(&l,"user")) { "1" } else { "0" })
                .replace("\u{1}v\u{2}", &esc(&json!(or(get(&l,"assetVersion"),"dev"))))
                .replace("\u{1}user_scripts\u{2}", &if truthy(get(&l,"user")) { format!("  \n{}  \n", HEAD_USER_SCRIPTS.replace("\u{1}v\u{2}", &esc(&json!(or(get(&l,"assetVersion"),"dev"))))) } else { "  \n".to_string() })
                .replace("\u{1}flash_json\u{2}", flash.as_str().unwrap_or(""))
        }

        "bottom-nav" => {
            let act = |p: &str| if get(&l,"currentPage").as_str()==Some(p) { "active" } else { "" };
            let mid = if truthy(get(&l,"isAgentUser")) { BOTTOM_NAV_AGENT } else { BOTTOM_NAV_NORMAL };
            let mut out = BOTTOM_NAV_TEMPLATE.replace("\u{1}mid\u{2}", mid)
                .replace("\u{1}reward\u{2}", if truthy(get(&l,"user")) && !truthy(get(&l,"isAgentUser")) { "<span class=\"pub-reward-count\" data-reward-total style=\"display:none;\"></span>\n    " } else { "\n    " })
                .replace("\u{1}nonce\u{2}", &esc(get(&l,"cspNonce")));
            for p in ["home","games","matches","my-bets","invitation","promotion","chat","profile"] {
                out = out.replace(&format!("\u{1}active_{p}\u{2}"), act(p));
            }
            for k in ["nav_home","menu_casino","menu_sports","my_bets","nav_invite","nav_promotions","nav_support","nav_profile"] {
                out = out.replace(&format!("\u{1}t_{k}\u{2}"), &te(k));
            }
            out
        }

        "games-launch-go" => {
            let mut out = render(root, "head", locals_json, lang, stamp);
            out += &format!("\n<style nonce=\"{}\">.launch-box {{ max-width: 420px; margin: 12vh auto; padding: 24px; text-align: center; }}</style>\n<main class=\"ui-card launch-box\">\n  <h1 class=\"u-text-1 text-xl font-bold mb-4\">{}</h1>\n  <a class=\"ui-btn ui-btn--primary ui-btn--block\" id=\"launch-go\" rel=\"noreferrer\" href=\"{}\">{}</a>\n</main>\n</body>\n</html>\n",
                esc(get(&l,"cspNonce")), esc(get(&l,"gameName")), esc(get(&l,"url")), te("games_launch_play"));
            out
        }
        "games-launch-confirm" => {
            let mut out = render(root, "head", locals_json, lang, stamp);
            out += &format!("\n<style nonce=\"{}\">.launch-box {{ max-width: 420px; margin: 12vh auto; padding: 24px; text-align: center; }}</style>\n<main class=\"ui-card launch-box\">\n  <h1 class=\"u-text-1 text-xl font-bold mb-4\">{}</h1>\n  <form method=\"POST\" action=\"{}\" id=\"launch-form\"{}>\n    <input type=\"hidden\" name=\"_csrf\" value=\"{}\">\n    <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block\">{}</button>\n  </form>\n  <p class=\"mt-4\"><a href=\"{}\">{}</a></p>\n</main>\n<script src=\"/js/views/game-launch.js\"></script>\n</body>\n</html>\n",
                esc(get(&l,"cspNonce")), esc(get(&l,"gameName")), esc(get(&l,"action")),
                if truthy(get(&l,"auto")) { " data-auto=\"1\"" } else { "" },
                esc(get(&l,"csrfToken")), te("games_launch_play"), esc(get(&l,"backHref")), te("back"));
            out
        }
        "profile-claim-center" => {
            let mut out = render(root, "head", locals_json, lang, stamp);
            out += &format!("\n<link rel=\"stylesheet\" href=\"/css/claim-center.css\">\n<body>\n<div class=\"cc-page\">\n  <div class=\"cc-bar\"><a class=\"cc-back\" href=\"/promotions\" data-back aria-label=\"back\">&#8249;</a><h1>{}</h1><span class=\"cc-bar-sp\"></span></div>\n  <div class=\"cc-banner\"></div>\n  \n  ",
                te("cc_title"));
            for (key, cls, sub, nm, desc) in [
                ("egg","cc-c1","cc_egg_sub","cc_egg_name","cc_egg_desc"),
                ("red","cc-c2","cc_red_sub","cc_red_name","cc_red_desc"),
                ("wheel","cc-c3","cc_wheel_sub","cc_wheel_name","cc_wheel_desc")] {
                out += &format!("\n  <div class=\"cc-item\">\n    <div class=\"cc-tag {cls}\"><span>{}</span><span>{}</span><span class=\"cc-date\" data-cc-date></span></div>\n    <div class=\"cc-mid\"><h2>{}</h2><p>{}<br>{}</p></div>\n    <div class=\"cc-right\"><small>{}</small>\n      <div class=\"cc-days\"><b>0</b><i>{}</i></div>\n      <div class=\"cc-time\" data-cc-time>--:--:--</div>\n      <button type=\"button\" class=\"cc-btn\" data-reward-modal=\"{key}\">{}</button></div>\n  </div>\n  ",
                    te("cc_coupon"), te(sub), te(nm), te("cc_prize"), te(desc), te("cc_fixed_date"), te("cc_day"), te("cc_claim"));
            }
            out += "\n</div>\n";
            out += &render(root, "reward-modal-assets", locals_json, lang, stamp);
            out += "\n<script src=\"/js/views/claim-center.js\"></script>\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out + "\n</body></html>\n"
        }
        "admin-sidebar" => {
            let groups = get(&l, "adminNav").as_array().cloned().unwrap_or_default();
            let cur = get(&l, "adminCur");
            let uname = { let u = get(get(&l, "user"), "username"); if truthy(u) { text(u) } else { "Admin".into() } };
            let role_key = if truthy(get(&l, "adminIsSuperAdmin")) { "admin_ui_role_super_admin" } else { "admin_ui_role_admin" };
            let href_of = |item: &Value| -> String {
                if truthy(get(item, "href")) { text(get(item, "href")) }
                else if let Some(t0) = get(item, "tabs").as_array().and_then(|a| a.first()) {
                    if truthy(get(t0, "href")) { text(get(t0, "href")) } else { "#".into() }
                } else { "#".into() }
            };
            let is_active = |item: &Value| truthy(cur) && truthy(get(cur, "item")) && get(get(cur, "item"), "id") == get(item, "id") && !get(item, "id").is_null();
            let link = |item: &Value, in_group: bool| -> String {
                let on = is_active(item);
                let (a_pad, inner_pad, close_pad, tail) = if in_group {
                    ("        ", "          ", "        ", "        ")
                } else {
                    ("      ", "        ", "      ", "")
                };
                format!("{a_pad}<a href=\"{}\" class=\"adm-nav__link{}\"{} title=\"{}\" data-nav-item>\n{inner_pad}<i class=\"fas {}\" aria-hidden=\"true\"></i><span class=\"adm-nav__label\">{}</span>\n{inner_pad}{}\n{close_pad}</a>\n{tail}",
                    esc(&json!(href_of(item))), if on { " is-active" } else { "" },
                    if on { " aria-current=\"page\"" } else { "" },
                    te(get(item, "labelKey").as_str().unwrap_or("")),
                    esc(get(item, "icon")), te(get(item, "labelKey").as_str().unwrap_or("")),
                    if truthy(get(item, "badge")) { format!("<span class=\"adm-badge\" data-live-badge=\"{}\"></span>", esc(get(item, "badge"))) } else { String::new() })
            };
            let mut out = format!("<div class=\"adm-backdrop\" id=\"adminSidebarBackdrop\" data-admin-nav=\"close-sidebar\"></div>\n<aside class=\"adm-sidebar\" id=\"adminSidebar\" aria-label=\"{}\">\n  <div class=\"adm-brand\">\n    <a class=\"adm-brand__link\" href=\"/admin\" aria-label=\"{}\">\n      <picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"adm-brand__logo\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"Bet420\" decoding=\"async\"></picture>\n      <span class=\"adm-brand__mark\" aria-hidden=\"true\">B4</span>\n      <span class=\"adm-brand__tag\">{}</span>\n    </a>\n    <button type=\"button\" class=\"adm-brand__btn adm-brand__btn--collapse\" data-admin-nav=\"collapse\" aria-pressed=\"false\" aria-label=\"{}\" title=\"{}\"><i class=\"fas fa-angles-left\" aria-hidden=\"true\"></i></button>\n    <button type=\"button\" class=\"adm-brand__btn adm-brand__btn--close\" data-admin-nav=\"close-sidebar\" aria-label=\"{}\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n  </div>\n\n  <button type=\"button\" class=\"adm-search\" data-palette-open aria-label=\"{}\" title=\"{}\">\n    <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i><span>{}</span><kbd class=\"adm-kbd\">Ctrl K</kbd>\n  </button>\n\n  <nav class=\"adm-nav\" id=\"adminNavRoot\" aria-label=\"{}\">\n    ",
                te("ash_sidebar_label"), te("ash_home_label"), te("admin_col_admin"),
                te("ash_collapse_sidebar"), te("ash_collapse_sidebar"), te("admin_ui_close_menu"),
                te("ash_search_label"), te("ash_search_label"), te("ash_search_placeholder"), te("ash_nav_label"));
            for group in &groups {
                let items = get(group, "items").as_array().cloned().unwrap_or_default();
                let group_active = truthy(cur) && truthy(get(cur, "group")) && get(get(cur, "group"), "id") == get(group, "id") && !get(group, "id").is_null();
                if items.len() == 1 {
                    out += &format!("    <div class=\"adm-nav__single\">\n{}    </div>\n    ", link(&items[0], false));
                } else {
                    let gb: Vec<String> = items.iter().filter(|i| truthy(get(i, "badge"))).map(|i| text(get(i, "badge"))).collect();
                    out += &format!("    <div class=\"adm-nav__group\" data-nav-group=\"{}\">\n      <button type=\"button\" class=\"adm-nav__group-btn\" aria-expanded=\"{}\" aria-controls=\"navgrp-{}\"{}>\n        <i class=\"fas {}\" aria-hidden=\"true\"></i><span>{}</span>\n        {}\n        <i class=\"fas fa-chevron-down adm-nav__chev\" aria-hidden=\"true\"></i>\n      </button>\n      <div class=\"adm-nav__items\" id=\"navgrp-{}\"{}>\n        ",
                        esc(get(group, "id")), if group_active { "true" } else { "false" }, esc(get(group, "id")),
                        if group_active { " data-nav-current" } else { "" },
                        esc(get(group, "icon")), te(get(group, "labelKey").as_str().unwrap_or("")),
                        if gb.is_empty() { String::new() } else { format!("<span class=\"adm-badge\" data-live-badge=\"{}\" data-group-badge></span>", esc(&json!(gb.join("+")))) },
                        esc(get(group, "id")), if group_active { "" } else { " hidden" });
                    for item in &items { out += &link(item, true); }
                    out += "      </div>\n    </div>\n    ";
                }
            }
            out += "    ";
            if groups.is_empty() { out += &format!("<p class=\"adm-nav__empty\">{}</p>", te("ash_nav_empty")); }
            let initials = crate::admin_ui::call(&json!({"op":"initials","args":[uname]}));
            out += &format!("\n  </nav>\n\n  <div class=\"adm-profile\">\n    <button type=\"button\" class=\"adm-profile__btn\" data-ui-menu-toggle=\"admProfileMenu\" aria-haspopup=\"menu\" aria-expanded=\"false\" aria-controls=\"admProfileMenu\">\n      <span class=\"ui-avatar\" aria-hidden=\"true\">{}</span>\n      <span class=\"adm-profile__text\"><span class=\"adm-profile__name\">{}</span><span class=\"adm-profile__role\">{}</span></span>\n      <i class=\"fas fa-ellipsis-vertical adm-profile__chev u-text-2\" aria-hidden=\"true\"></i>\n    </button>\n    ",
                esc(&initials), esc(&json!(uname)), te(role_key));
            out += &render(root, "account-menu", &merged(&l, json!({"menuId": "admProfileMenu"})).to_string(), lang, stamp);
            out + "\n  </div>\n</aside>\n"
        }
        "admin-layout" => {
            let part = or(get(&l, "part"), "full");
            let v = esc(&json!(or(get(&l, "assetVersion"), "dev")));
            let resolved = if get(&l, "__resolved").is_object() { get(&l, "__resolved").clone() }
                else { json!({"current": null, "tabs": [], "breadcrumb": [], "title": null, "desc": null}) };
            let mut out = String::new();
            if part != "close" {
                let ph = get(&l, "pageHeader");
                let tabs = get(&resolved, "tabs").as_array().cloned().unwrap_or_default();
                let tabbed = tabs.len() > 1;
                let crumbs = { let c = get(&resolved, "breadcrumb").as_array().cloned().unwrap_or_default();
                    if !c.is_empty() { Value::Array(c) }
                    else if truthy(get(ph, "phTitle")) { json!([{"label": get(ph, "phTitle")}]) }
                    else { json!([]) } };
                let title_v = if truthy(get(&l, "title")) { get(&l, "title").clone() }
                    else if truthy(get(&resolved, "title")) { get(&resolved, "title").clone() }
                    else { json!("Panel") };
                let aui = { let mut m = serde_json::Map::new();
                    for (k, key) in [("ok", "aui_js_ok"), ("cancel", "aui_js_cancel"), ("close", "aui_js_close"), ("copied", "aui_js_copied"), ("copy_failed", "aui_js_copy_failed"), ("reason", "aui_js_reason"), ("reason_required", "aui_js_reason_required"), ("show", "aui_js_show"), ("hide", "aui_js_hide"), ("confirm_title", "aui_js_confirm_title"), ("status_ok", "ash_status_ok"), ("status_warn", "ash_status_warn"), ("status_down", "ash_status_down"), ("status_unknown", "ash_status_unknown"), ("system_status", "ash_system_status"), ("feed_empty", "ash_feed_empty"), ("feed_failed", "ash_feed_failed"), ("feed_deposit", "ash_feed_deposit"), ("feed_withdraw", "ash_feed_withdraw"), ("feed_provider", "ash_feed_provider"), ("feed_provider_sync", "ash_feed_provider_sync"), ("comp_server", "ash_comp_server"), ("comp_database", "ash_comp_database"), ("comp_redis", "ash_comp_redis"), ("comp_queue", "ash_comp_queue"), ("comp_backup", "ash_comp_backup"), ("comp_providers", "ash_comp_providers"), ("new_alert", "ash_new_alert"), ("new_deposit", "ash_new_deposit"), ("new_withdraw", "ash_new_withdraw"), ("new_chat", "ash_new_chat"), ("pl_placeholder", "apl_placeholder"), ("pl_label", "apl_label"), ("pl_pages", "apl_pages"), ("pl_actions", "apl_actions"), ("pl_users", "apl_users"), ("pl_transactions", "apl_transactions"), ("pl_no_results", "apl_no_results"), ("pl_searching", "apl_searching"), ("pl_hint_move", "apl_hint_move"), ("pl_hint_open", "apl_hint_open"), ("pl_hint_close", "apl_hint_close"), ("pl_user_meta", "apl_user_meta"), ("pl_banned", "apl_banned"), ("st_pending", "aui_status_pending"), ("st_approved", "aui_status_approved"), ("st_rejected", "aui_status_rejected"), ("dash_deposit", "adash_type_deposit"), ("dash_withdraw", "adash_type_withdraw")] { m.insert(k.into(), json!(t(key))); }
                    Value::Object(m) };
                let palette = if get(&l, "__palette").is_object() { get(&l, "__palette").clone() } else { json!({"items": [], "actions": []}) };
                let flash = json!({
                    "success": if get(&l, "success").is_array() { get(&l, "success").clone() } else { json!([]) },
                    "error": if get(&l, "error").is_array() { get(&l, "error").clone() } else { json!([]) }});
                out += &format!("<!DOCTYPE html>\n<html lang=\"{}\" data-theme=\"dark\">\n<head>\n    <meta charset=\"UTF-8\">\n    \n    <meta name=\"viewport\" content=\"{}\">\n    <meta name=\"robots\" content=\"noindex, nofollow\">\n    <title>{} · Bet420 Admin</title>\n    <script src=\"/js/admin-theme-init.js?v={v}\"></script>\n    <link rel=\"preload\" href=\"/fonts/admin/inter-latin-400-normal.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n    <link rel=\"preload\" href=\"/fonts/admin/hind-siliguri-bengali-400-normal.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n    <link rel=\"stylesheet\" href=\"/css/admin-tokens.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/fonts/fontawesome/css/all.min.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/css/tailwind.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/css/admin-ui.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/css/admin-layout.css?v={v}\">\n    <link rel=\"stylesheet\" href=\"/css/admin-pages.css?v={v}\">\n    \n    <link rel=\"manifest\" href=\"/admin-manifest.json\">\n    <meta name=\"apple-mobile-web-app-capable\" content=\"yes\">\n    <meta name=\"apple-mobile-web-app-status-bar-style\" content=\"black-translucent\">\n    <meta name=\"apple-mobile-web-app-title\" content=\"{}\">\n    <meta name=\"mobile-web-app-capable\" content=\"yes\">\n    <meta name=\"theme-color\" content=\"rgb(7, 10, 15)\">\n    <link rel=\"apple-touch-icon\" href=\"/icon-192.png\">\n    <link rel=\"icon\" href=\"/icon-192.png\">\n    \n    <meta name=\"csrf-token\" content=\"{}\">\n    <script src=\"/js/csrf-inject.js?v={v}\"></script>\n    <meta name=\"ui-confirm-ok\" content=\"{}\">\n    <meta name=\"ui-confirm-cancel\" content=\"{}\">\n    <meta name=\"ui-confirm-user-label\" content=\"{}\">\n    <meta name=\"ui-confirm-amount-label\" content=\"{}\">\n</head>\n<body class=\"adm-root\">\n    <a class=\"adm-skip\" href=\"#adm-content\">{}</a>\n    <script type=\"application/json\" id=\"admin-js-i18n\">{}</script>\n    <script type=\"application/json\" id=\"aui-i18n\">{}</script>\n    <script type=\"application/json\" id=\"admin-palette-data\">{}</script>\n    <script type=\"application/json\" id=\"admin-partials-flashConfig\">{}</script>\n    <script src=\"/js/views/admin-partials-flash.js?v={v}\"></script>\n    <div id=\"bet420-toast-root\" class=\"ui-toast-root\" aria-live=\"polite\" role=\"status\"></div>\n\n    <div class=\"adm-shell\">\n        ",
                    if get(&l, "lang").as_str() == Some("en") { "en" } else { "bn" },
                    if truthy(get(&l, "desktop")) { "width=1280, viewport-fit=cover" } else { "width=device-width, initial-scale=1.0, viewport-fit=cover" },
                    esc(&title_v), te("apw_admin_title"),
                    esc(&json!(or(get(&l, "csrfToken"), ""))),
                    te("ui_confirm_ok"), te("ui_confirm_cancel"), te("aui_confirm_user"), te("aui_confirm_amount"),
                    te("ash_skip_to_content"),
                    json_safe(if truthy(get(&l, "adminJsLabels")) { get(&l, "adminJsLabels").clone() } else { json!({}) }),
                    json_safe(aui), json_safe(palette), json_safe(flash));
                out += &render(root, "admin-sidebar", &merged(&l, json!({"adminCur": get(&resolved, "current")})).to_string(), lang, stamp);
                out += "\n        <div class=\"adm-main\">\n            ";
                out += &render(root, "topbar", &merged(&l, json!({"adminCrumbs": crumbs,
                    "pageTitleFallback": if truthy(get(&l, "title")) { get(&l, "title").clone() } else { Value::Null }})).to_string(), lang, stamp);
                out += &format!("\n            <main id=\"adm-content\" class=\"adm-content admin-content-scroll\"{} tabindex=\"-1\">\n                ",
                    if truthy(get(&l, "pageId")) { format!(" data-page=\"{}\"", esc(get(&l, "pageId"))) } else { String::new() });
                out += &render(root, "load-error", &l.to_string(), lang, stamp);
                out += "\n                ";
                let ph_actions = if truthy(ph) && truthy(get(ph, "phActions")) { get(ph, "phActions").clone() } else { Value::Null };
                let ph_actions_html = if truthy(ph) && truthy(get(ph, "phActionsHtml")) { get(ph, "phActionsHtml").clone() } else { Value::Null };
                if tabbed {
                    out += "                <div class=\"adm-pagehead\">\n                    ";
                    out += &render(root, "page-header", &merged(&l, json!({"phTitle": get(&resolved, "title"),
                        "phSubtitle": get(&resolved, "desc"), "phActions": ph_actions, "phActionsHtml": ph_actions_html})).to_string(), lang, stamp);
                    out += "\n                    ";
                    out += &render(root, "tabs", &merged(&l, json!({"tabsList": get(&resolved, "tabs"),
                        "tabsLabel": get(&resolved, "title")})).to_string(), lang, stamp);
                    out += "\n                </div>\n                ";
                } else if truthy(ph) {
                    out += "                ";
                    out += &render(root, "page-header", &merged(&l, json!({
                        "phTitle": if truthy(get(ph, "phTitle")) { get(ph, "phTitle").clone() } else { get(&resolved, "title").clone() },
                        "phSubtitle": if truthy(get(ph, "phSubtitle")) { get(ph, "phSubtitle").clone() }
                            else if truthy(get(ph, "phTitle")) { Value::Null } else { get(&resolved, "desc").clone() },
                        "phActions": ph_actions, "phActionsHtml": ph_actions_html})).to_string(), lang, stamp);
                    out += "\n                ";
                } else if truthy(get(&resolved, "current")) && get(&l, "navHeader") != &json!(false) {
                    out += "                ";
                    out += "                ";
                    out += &render(root, "page-header", &merged(&l, json!({"phTitle": get(&resolved, "title"),
                        "phSubtitle": get(&resolved, "desc"), "phActions": null, "phActionsHtml": null})).to_string(), lang, stamp);
                    out += "\n                ";
                }
            }
            if part == "full" {
                out += &or(get(&l, "body"), "");
                out += "\n";
            }
            if part != "open" {
                out += &format!("            </main>\n        </div>\n    </div>\n\n    \n    <div class=\"adm-palette\" id=\"adminPalette\" hidden>\n        <div class=\"adm-palette__box\" role=\"dialog\" aria-modal=\"true\" aria-label=\"{}\">\n            <div class=\"adm-palette__field\">\n                <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n                <input class=\"adm-palette__input\" id=\"adminPaletteInput\" type=\"text\" role=\"combobox\" aria-expanded=\"true\" aria-controls=\"adminPaletteList\" aria-autocomplete=\"list\" autocomplete=\"off\" spellcheck=\"false\" placeholder=\"{}\" aria-label=\"{}\">\n                <kbd class=\"adm-kbd\">Esc</kbd>\n            </div>\n            <ul class=\"adm-palette__list\" id=\"adminPaletteList\" role=\"listbox\" aria-label=\"{}\"></ul>\n            <div class=\"adm-palette__foot\" aria-hidden=\"true\"><span><kbd class=\"adm-kbd\">↑</kbd> <kbd class=\"adm-kbd\">↓</kbd> {}</span><span><kbd class=\"adm-kbd\">Enter</kbd> {}</span><span><kbd class=\"adm-kbd\">Esc</kbd> {}</span></div>\n        </div>\n    </div>\n\n    <script src=\"/js/admin-ui.js?v={v}\"></script>\n    <script src=\"/js/admin-stepup.js?v={v}\"></script>\n    <script src=\"/js/views/admin-partials-admin-layout.js?v={v}\"></script>\n    ",
                    te("apl_label"), te("apl_placeholder"), te("apl_placeholder"), te("apl_label"),
                    te("apl_hint_move"), te("apl_hint_open"), te("apl_hint_close"));
                out += &render(root, "admin-bottom-nav", &merged(&l, json!({"adminCur": get(&resolved, "current")})).to_string(), lang, stamp);
                out += &format!("\n    <script src=\"/js/views/admin-partials-bottom-nav.js?v={v}\"></script>\n    <script src=\"/js/admin-copy.js?v={v}\"></script>\n    <script src=\"/js/ui-hooks.js\"></script>\n</body>\n</html>\n");
            }
            out
        }
        "admin-telegram-link" => {
            let mut out = admin_layout(root, &l, lang, stamp, json!({"pageId": "telegram-link", "part": "open",
                "title": t("tg_link_title"), "active": "telegram",
                "pageHeader": {"phTitle": t("tg_link_title"), "phSubtitle": null}}));
            out += &format!("\n<form method=\"POST\" action=\"/admin/telegram/my-link\" class=\"ui-card p-6 space-y-5\">\n  <p class=\"text-sm u-text-2\">{}</p>\n  <div>\n    <label class=\"ui-label\" for=\"tgUserId\">{}</label>\n    <input id=\"tgUserId\" type=\"text\" name=\"telegram_user_id\" inputmode=\"numeric\" maxlength=\"15\" value=\"{}\" class=\"ui-input w-full font-mono\">\n  </div>\n  <div class=\"flex gap-2\">\n    <input type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"🔐 {}\" aria-label=\"{}\" class=\"ui-input w-40 font-mono\">\n    <button type=\"submit\" class=\"ui-btn ui-btn--primary\">{}</button>\n  </div>\n</form>\n",
                te("tg_link_hint"), te("tg_link_label"), esc(get(&l, "current")),
                te("admin_2fa_stepup_placeholder"), te("admin_2fa_stepup_placeholder"), te("ap5_save_changes"));
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-legacy-admins" => {
            let users = get(&l, "users").as_array().cloned().unwrap_or_default();
            let roles = get(&l, "roles").as_array().cloned().unwrap_or_default();
            let options: String = roles.iter().filter(|r| get(r, "key").as_str() != Some("super_admin"))
                .map(|r| format!("<option value=\"{}\">{}</option>", esc_q(get(r, "key")), esc_q(get(r, "name")))).collect();
            let mut rows = String::new();
            for u in &users {
                rows += &format!("<tr>\n      <td>{}</td><td>{}</td><td>{}</td>\n      <td><form method=\"POST\" action=\"/admin/user-roles/{}/assign\" class=\"flex gap-2\">\n        <select name=\"role_key\" class=\"ui-select\" required>\n          <option value=\"\">- choose role -</option>\n          {}\n        </select>\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">Save</button>\n      </form></td></tr>",
                    esc_q(get(u, "username")),
                    esc_q(&json!(or(get(u, "email"), "-"))), esc_q(&json!(or(get(u, "phone"), "-"))),
                    string_of(u.get("id")), options);
            }
            if rows.is_empty() { rows = "<tr><td colspan=\"4\">No legacy admins.</td></tr>".into(); }
            let body = format!("\n<div class=\"max-w-4xl mx-auto\">\n  <h1 class=\"text-lg font-bold mb-2\">Legacy Admins (no role_key)</h1>\n  <p class=\"text-sm mb-5\">Read-only list. Current access is unchanged. Assign a role below (works from phone).</p>\n  <div class=\"ui-card overflow-x-auto\"><table class=\"ui-table ui-table--cards\">\n    <thead><tr><th>Username</th><th>Email</th><th>Phone</th><th>Assign role</th></tr></thead>\n    <tbody>\n    {}\n    </tbody></table></div>\n</div>", rows);
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "legacy-admins",
                "title": "Legacy Admins", "active": "user-roles", "body": body}));
            format!("\n{out}\n")
        }
        "admin-cron-job-logs" => {
            let job = get(&l, "job");
            let label = string_of(job.get("label"));
            let logs = get(&l, "logs").as_array().cloned().unwrap_or_default();
            let en = get(&l, "lang").as_str() == Some("en");
            let when = |v: Option<&Value>| if en { gb_datetime(v) } else { locale_date(v, false) };
            let mut out = admin_layout(root, &l, lang, stamp, json!({"pageId": "cron-job-logs", "part": "open",
                "title": format!("{label} — {}", t("acj_history")), "active": "cron-jobs",
                "pageHeader": {"phTitle": format!("{label} — Execution History"), "phSubtitle": get(job, "description")}}));
            out += &format!("\n  \n    \n    \n      \n      \n\n      <a class=\"dz44-1\" href=\"/admin/cron-jobs\"><i class=\"fas fa-arrow-left\"></i> {}</a>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">{}</div>\n        <div class=\"dz44-2\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th><th>{}</th></tr></thead>\n            <tbody>\n              ",
                te("admin_back_to_cron_monitor"),
                esc(&json!(js_replace(&t("acj_all_runs"), "{n}", &logs.len().to_string()))),
                te("admin_col_status"), te("admin_col_attempts"), te("admin_col_duration"),
                te("admin_col_triggered_by"), te("admin_col_message"), te("admin_col_started"), te("admin_col_finished"));
            if !logs.is_empty() {
                out += "\n                ";
                for log in &logs {
                    out += &format!("\n                  <tr>\n                    <td><span class=\"ui-badge {}\">{}</span></td>\n                    <td>{}</td>\n                    <td>{}ms</td>\n                    <td class=\"dz44-3\">{}</td>\n                    <td class=\"dz44-4\">{}</td>\n                    <td class=\"dz44-3\">{}</td>\n                    <td class=\"dz44-3\">{}</td>\n                  </tr>\n                ",
                        if get(log, "status").as_str() == Some("success") { "ui-badge--success" } else { "ui-badge--danger" },
                        esc(get(log, "status")), esc(get(log, "attempts")), esc(get(log, "duration_ms")),
                        esc(get(log, "triggered_by")), esc(get(log, "message")),
                        esc(&json!(when(log.get("started_at")))),
                        esc(&json!(if truthy(get(log, "finished_at")) { when(log.get("finished_at")) } else { "—".into() })));
                }
                out += "\n              ";
            } else {
                out += &format!("\n                <tr><td class=\"dz44-5\" colspan=\"7\">{}</td></tr>\n              ", te("admin_empty_job_logs"));
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-user-roles" => {
            let users = get(&l, "users").as_array().cloned().unwrap_or_default();
            let roles = get(&l, "roles").as_array().cloned().unwrap_or_default();
            let eh = |v: &Value| crate::admin_ui::escape_html(v);
            let mut rows = String::new();
            for u in &users {
                let role_key = get(u, "role_key");
                let badge = if truthy(role_key) {
                    format!("<span class=\"ui-badge ui-badge--brand\">{}</span>", eh(role_key))
                } else {
                    format!("<span class=\"ui-badge ui-badge--danger\">{}</span>", t("admin_role_none"))
                };
                let options: String = roles.iter().map(|r| format!("<option value=\"{}\" {}>{}</option>",
                    string_of(r.get("key")),
                    if strict_eq(u.get("role_key"), r.get("key")) { "selected" } else { "" },
                    eh(get(r, "name")))).collect();
                rows += &format!("\n          <tr class=\"\">\n            <td class=\"\">{}</td>\n            <td class=\"is-muted\">{}</td>\n            <td class=\"\">{}</td>\n            <td class=\"\">\n              <form method=\"POST\" action=\"/admin/user-roles/{}/assign\" class=\"flex gap-2\">\n                <select name=\"role_key\" class=\"ui-select\" required>\n                  {}\n                  {}\n                </select>\n                <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\">{}</button>\n              </form>\n            </td>\n          </tr>\n        ",
                    eh(get(u, "username")), eh(&json!(or(get(u, "email"), "-"))), badge,
                    string_of(u.get("id")),
                    if truthy(role_key) { String::new() } else { format!("<option value=\"\">{}</option>", t("admin_role_none")) },
                    options, t("aur_save"));
            }
            if rows.is_empty() {
                rows = format!("<tr><td colspan=\"4\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aur_no_admins"));
            }
            let body = format!("\n<div class=\"max-w-4xl mx-auto\">\n  <div class=\"flex items-center justify-between mb-5\">\n    <a href=\"/admin/roles\" class=\"text-sm u-text-2\"><i class=\"fas fa-arrow-left\"></i> {}</a>\n  </div>\n\n  <form method=\"GET\" action=\"/admin/user-roles\" class=\"mb-5\">\n    <input type=\"text\" name=\"q\" value=\"{}\" placeholder=\"{}\" class=\"ui-input w-full md:w-80\">\n  </form>\n\n  <div class=\"ui-card overflow-x-auto\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead><tr class=\"text-left is-muted\">\n        <th class=\"\">{}</th><th class=\"\">{}</th><th class=\"\">{}</th><th class=\"\">{}</th>\n      </tr></thead>\n      <tbody>\n        {}\n      </tbody>\n    </table>\n  </div>\n</div>\n",
                t("aur_back_roles"), eh(get(&l, "search")), t("aur_search"),
                t("ap5_username"), t("ap5_email"), t("aur_current_role"), t("aur_assign_role"), rows);
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "user-roles",
                "title": t("ap5_user_role_assignment"), "active": "user-roles", "body": body}));
            format!("\n{out}\n")
        }
        "admin-2fa-verify" => {
            let mut out = auth_shell(root, &l, lang, stamp, json!({"part": "open",
                "authTitle": t("admin_title_2fa_verify"), "authIcon": "fa-shield-halved",
                "authHeading": t("admin_2fa_verify_heading"),
                "authText": js_replace(&t("a2f_verify_hint"), "{user}", &string_of(l.get("username")))}));
            out += "\n\n      ";
            if truthy(get(&l, "error")) {
                out += &format!("\n      <div class=\"ui-alert ui-alert--danger u-mb-0\" role=\"alert\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>{}</span></div>\n      ", esc(get(&l, "error")));
            }
            out += &format!("\n\n      <form action=\"/admin/login/2fa\" method=\"POST\" class=\"adm-auth__form\" id=\"totpForm\">\n        <div class=\"ui-field\">\n          <label class=\"ui-label u-center\" for=\"totpToken\">{}</label>\n          <input id=\"totpToken\" class=\"ui-input adm-auth__otp\" type=\"text\" name=\"token\" inputmode=\"numeric\" pattern=\"[0-9]*\" maxlength=\"6\"\n                 autocomplete=\"one-time-code\" autofocus placeholder=\"······\">\n        </div>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\" data-ui-busy>\n          <i class=\"fas fa-check\" aria-hidden=\"true\"></i><span>{}</span>\n        </button>\n      </form>\n\n      <button type=\"button\" class=\"adm-auth__link\" data-toggle-backup>{}</button>\n\n      <form action=\"/admin/login/2fa\" method=\"POST\" class=\"adm-auth__form\" id=\"backupForm\" hidden>\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"backupCode\">{}</label>\n          <input id=\"backupCode\" class=\"ui-input adm-auth__otp\" type=\"text\" name=\"backupCode\" placeholder=\"XXXXX-XXXXX\" autocomplete=\"off\">\n        </div>\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\">{}</button>\n      </form>\n\n      <a href=\"/admin/login\" class=\"adm-auth__link\">{}</a>\n\n",
                te("admin_2fa_authenticator_code"), te("admin_btn_verify"), te("admin_2fa_no_access"),
                te("admin_backup_code"), te("admin_2fa_verify_backup"), te("admin_2fa_other_account"));
            out + &auth_shell(root, &l, lang, stamp, json!({"part": "close", "authScripts": ["/js/views/admin-2fa-verify.js"]})) + "\n"
        }

        "navbar" => {
            let user = get(&l, "user");
            let lang_v = get(&l, "lang").as_str();
            let sm_on = |k: &str| match l.get("features") { None => true, Some(f) => truthy(get(f, k)) };
            let sm_money = !truthy(get(&l, "isAgentUser"));
            let sm_links = get(&l, "communityLinks");
            let sm_social: Vec<(&str, &str, String)> = [("Telegram", "fa-telegram", "telegram"), ("Facebook", "fa-facebook", "facebook")]
                .iter().filter(|(_, _, k)| truthy(get(sm_links, k))).map(|(n, i, k)| (*n, *i, text(get(sm_links, k)))).collect();
            let mut out = String::new();
            out += "<style nonce=\"";
            out += &esc(get(&l,"cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .sp1-4.sp1-4.sp1-4 { color: var(--text-accent); font-family: 'Teko', sans-serif; font-size: 1.8rem; letter-spacing: 1px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .qq1-2 { display: flex; align-items: center; gap: 12px; }\n  .qq1-13 { position: relative; z-index: 1000; }\n  .qq1-14 { background: none; border: none; color: var(--text-main); font-size: 24px; cursor: pointer; padding: 0 12px; }\n  .qq1-16 { display: flex; gap: 8px; }\n  .side-menu .sm { min-height: 100%; display: flex; flex-direction: column; padding: calc(14px + env(safe-area-inset-top, 0px)) 0 calc(14px + env(safe-area-inset-bottom, 0px)); color: var(--text-main); }\n  .side-menu button.sm-x { align-self: flex-end; width: 40px; height: 40px; min-height: 0 !important; margin: 0 12px; padding: 0 !important; display: grid; place-items: center; border: 0 !important; background: none !important; box-shadow: none !important; color: var(--text-main) !important; font-size: 26px; cursor: pointer; }\n  .sm-user { display: flex; align-items: center; gap: 14px; padding: 2px 16px 0; }\n  .sm-av { flex: 0 0 68px; height: 68px; border-radius: 20px; display: grid; place-items: center; background: linear-gradient(135deg, #00d49a, #2fb2f0) center / cover no-repeat; color: #03181a !important; -webkit-text-fill-color: #03181a !important; font-size: 28px; font-weight: 800; text-decoration: none; }\n  .sm-id { min-width: 0; }\n  .sm-name { font-weight: 700; font-size: 15px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .sm-bal { display: inline-flex; align-items: center; gap: 8px; margin-top: 6px; padding: 6px 6px 6px 14px; border-radius: 20px; background: rgba(127, 140, 150, .16); font-size: 17px; font-weight: 800; }\n  .side-menu .sm-bal button { width: 30px; height: 30px; min-width: 0; min-height: 0 !important; padding: 0 !important; display: grid; place-items: center; border: 0 !important; border-radius: 50%; background: none !important; box-shadow: none !important; color: var(--text-main) !important; font-size: 14px; cursor: pointer; }\n  .sm-money { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; padding: 18px 14px; border-bottom: 1px solid var(--border-glass); }\n  .side-menu a.sm-btn { display: grid; place-items: center; min-height: 46px; border-radius: 23px; font-size: 16px; font-weight: 800; text-decoration: none; background: rgba(127, 140, 150, .22); color: var(--text-main) !important; -webkit-text-fill-color: currentColor !important; }\n  .side-menu a.sm-btn.is-main { background: linear-gradient(100deg, #00d49a, #2fb2f0); color: #03181a !important; }\n  .sm-list { padding: 8px 0; }\n  .side-menu .sm-row { display: flex; align-items: center; gap: 16px; width: 100%; min-height: 54px; padding: 6px 18px !important; border: 0 !important; border-radius: 0; background: none !important; box-shadow: none !important; font: inherit; font-size: 17px; font-weight: 600; text-align: left; text-decoration: none; color: var(--text-main) !important; cursor: pointer; list-style: none; }\n  .side-menu .sm-row:active { background: rgba(127, 140, 150, .16) !important; }\n  .side-menu .sm-row > i:first-child { flex: 0 0 30px; text-align: center; font-size: 23px; color: var(--text-main) !important; -webkit-text-fill-color: currentColor !important; }\n  .side-menu .sm-row > span:nth-child(2) { flex: 1; min-width: 0; }\n  .side-menu .sm-row .sm-go { font-size: 14px; opacity: .75; transition: transform .2s; }\n  .side-menu .sm-row::-webkit-details-marker { display: none; }\n  .side-menu details[open] .sm-go { transform: rotate(90deg); }\n  .side-menu .sm-row .sm-flag { flex: 0 0 30px; width: 30px; height: 30px; }\n  .sm-sub { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; padding: 2px 18px 12px 64px; }\n  .side-menu .sm-sub a { display: flex; align-items: center; justify-content: center; gap: 8px; min-height: 42px; border-radius: 12px; font-size: 15px; font-weight: 700; text-decoration: none; color: var(--text-main) !important; background: rgba(127, 140, 150, .16); border: 1.5px solid transparent; }\n  .side-menu .sm-sub a.active { border-color: #14c9b0; }\n  .sm-sw { flex: 0 0 46px; height: 26px; border-radius: 13px; padding: 3px; background: rgba(127, 140, 150, .4); }\n  .sm-sw::before { content: ''; display: block; width: 20px; height: 20px; border-radius: 50%; background: #fff; transition: transform .2s; }\n  body:not(.light-mode) .sm-sw { background: linear-gradient(100deg, #00d49a, #2fb2f0); }\n  body:not(.light-mode) .sm-sw::before { transform: translateX(20px); }\n  .side-menu a.sm-out { margin-top: auto; display: flex; align-items: center; justify-content: center; gap: 14px; min-height: 60px; border-top: 1px solid var(--border-glass); font-size: 20px; font-weight: 800; text-decoration: none; color: var(--text-main) !important; }\n  .nav-icon-link .nav-count { position: absolute; top: -5px; right: -6px; min-width: 18px; height: 18px; padding: 0 4px; box-sizing: border-box; border-radius: 9px; background: #e5262f; color: #fff !important; -webkit-text-fill-color: #fff !important; font-size: 11px; font-weight: 800; line-height: 18px; text-align: center; }\n</style>\n";
            out += "\n<div class=\"side-menu\" id=\"sideMenu\">\n  <div class=\"sm\">\n    <button type=\"button\" class=\"sm-x\" id=\"lvClose\" aria-label=\"";
            out += &te("ann_close");
            out += "\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n    ";
            if truthy(user) {
                out += "\n    <div class=\"sm-user\">\n      <a class=\"sm-av\" href=\"/profile\" aria-label=\"";
                out += &te("menu_profile");
                out += "\" ";
                if truthy(get(user,"avatar")) {
                    out += "data-sm-avatar=\"";
                    out += &esc(get(user,"avatar"));
                    out += "\"";
                }
                out += ">";
                out += &esc(&json!(if truthy(get(user,"avatar")) { String::new() } else { text(get(user,"username")).chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default() }));
                out += "</a>\n      <div class=\"sm-id\">\n        <div class=\"sm-name\">";
                out += &esc(get(user,"username"));
                out += "</div>\n        <div class=\"sm-bal\"><span>৳ <span class=\"js-balance\">";
                out += &esc(&json!(locale_num(user.get("coins"), lang_v == Some("en"))));
                out += "</span></span><button type=\"button\" data-navbar-action=\"refresh-balance\" aria-label=\"";
                out += &te("refresh");
                out += "\"><i class=\"fas fa-sync-alt\" aria-hidden=\"true\"></i></button></div>\n      </div>\n    </div>\n    ";
                if sm_money {
                    out += "\n    <div class=\"sm-money\">\n      ";
                    if sm_on("deposit") {
                        out += "<a class=\"sm-btn\" href=\"/payment/deposit\">";
                        out += &te("menu_deposit");
                        out += "</a>";
                    }
                    out += "\n      ";
                    if sm_on("withdrawal") {
                        out += "<a class=\"sm-btn is-main\" href=\"/payment/withdraw\">";
                        out += &te("menu_withdraw");
                        out += "</a>";
                    }
                    out += "\n    </div>\n    ";
                }
                out += "\n    ";
            } else {
                out += "\n    <div class=\"sm-money\">\n      <a class=\"sm-btn\" href=\"/login\">";
                out += &te("login");
                out += "</a>\n      <a class=\"sm-btn is-main\" href=\"/register\">";
                out += &te("register");
                out += "</a>\n    </div>\n    ";
            }
            out += "\n    <div class=\"sm-list\">\n      ";
            if sm_money && sm_on("deposit") {
                out += "<a class=\"sm-row\" href=\"/payment/deposit\"><i class=\"fas fa-building-columns\" aria-hidden=\"true\"></i><span>";
                out += &te("menu_deposit");
                out += "</span></a>";
            }
            out += "\n      ";
            if sm_money && sm_on("withdrawal") {
                out += "<a class=\"sm-row\" href=\"/payment/withdraw\"><i class=\"fas fa-money-bill-transfer\" aria-hidden=\"true\"></i><span>";
                out += &te("menu_withdraw");
                out += "</span></a>";
            }
            out += "\n      ";
            if sm_money && sm_on("referral") {
                out += "<a class=\"sm-row\" href=\"/extra/invitation\"><i class=\"fas fa-share\" aria-hidden=\"true\"></i><span>";
                out += &te("sm_share");
                out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></a>";
            }
            out += "\n      <a class=\"sm-row\" href=\"/profile/history\"><i class=\"fas fa-file-invoice\" aria-hidden=\"true\"></i><span>";
            out += &te("sm_history");
            out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></a>\n      ";
            if sm_money && sm_on("live_chat") {
                out += "<a class=\"sm-row\" href=\"/chat\"><i class=\"fas fa-headset\" aria-hidden=\"true\"></i><span>";
                out += &te("sm_service");
                out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></a>";
            }
            out += "\n      ";
            if !sm_social.is_empty() {
                out += "\n      <details>\n        <summary class=\"sm-row\"><i class=\"fas fa-circle-nodes\" aria-hidden=\"true\"></i><span>";
                out += &te("sm_social");
                out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></summary>\n        <div class=\"sm-sub\">";
                for x in &sm_social {
                    out += "<a href=\"";
                    out += &esc(&json!(x.2));
                    out += "\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab ";
                    out += &esc(&json!(x.1));
                    out += "\" aria-hidden=\"true\"></i>";
                    out += &esc(&json!(x.0));
                    out += "</a>";
                }
                out += "</div>\n      </details>\n      ";
            }
            out += "\n      ";
            if !truthy(get(&l,"inApp")) {
                out += "<a class=\"sm-row\" href=\"/app/update\"><i class=\"fas fa-download\" aria-hidden=\"true\"></i><span>";
                out += &te("hp_app_btn");
                out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></a>";
            }
            out += "\n      <details>\n        <summary class=\"sm-row\">";
            if lang_v == Some("en") {
                out += "<svg class=\"sm-flag\" viewBox=\"0 0 30 30\" aria-hidden=\"true\"><clipPath id=\"smf\"><circle cx=\"15\" cy=\"15\" r=\"15\"/></clipPath><g clip-path=\"url(#smf)\"><path fill=\"#012169\" d=\"M0 0h30v30H0z\"/><path stroke=\"#fff\" stroke-width=\"6\" d=\"M0 0l30 30M30 0L0 30\"/><path stroke=\"#c8102e\" stroke-width=\"2.4\" d=\"M0 0l30 30M30 0L0 30\"/><path stroke=\"#fff\" stroke-width=\"9\" d=\"M15 0v30M0 15h30\"/><path stroke=\"#c8102e\" stroke-width=\"5\" d=\"M15 0v30M0 15h30\"/></g></svg>";
            } else {
                out += "<svg class=\"sm-flag\" viewBox=\"0 0 30 30\" aria-hidden=\"true\"><circle cx=\"15\" cy=\"15\" r=\"15\" fill=\"#006a4e\"/><circle cx=\"13.5\" cy=\"15\" r=\"6.4\" fill=\"#f42a41\"/></svg>";
            }
            out += "<span>";
            out += &te(if lang_v == Some("en") { "sm_lang_en" } else { "sm_lang_bn" });
            out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></summary>\n        <div class=\"sm-sub\"><a href=\"/lang/bn\" class=\"";
            out += &esc(&json!(if lang_v == Some("en") { "" } else { "active" }));
            out += "\">";
            out += &te("sm_lang_bn");
            out += "</a><a href=\"/lang/en\" class=\"";
            out += &esc(&json!(if lang_v == Some("en") { "active" } else { "" }));
            out += "\">";
            out += &te("sm_lang_en");
            out += "</a></div>\n      </details>\n      <button type=\"button\" class=\"sm-row\" id=\"theme-toggle-side\"><i class=\"fas fa-moon nav-theme-icon\" aria-hidden=\"true\"></i><span>";
            out += &te("sm_dark");
            out += "</span><span class=\"sm-sw\" aria-hidden=\"true\"></span></button>\n      ";
            if truthy(user) && get(user,"role").as_str() == Some("admin") {
                out += "<a class=\"sm-row\" href=\"/admin\"><i class=\"fas fa-gear\" aria-hidden=\"true\"></i><span>";
                out += &te("menu_admin");
                out += "</span><i class=\"fas fa-chevron-right sm-go\" aria-hidden=\"true\"></i></a>";
            }
            out += "\n    </div>\n    ";
            if truthy(user) {
                out += "<a href=\"/logout\" class=\"sm-out\" data-confirm=\"";
                out += &te("auth_logout_confirm_body");
                out += "\" data-confirm-danger data-confirm-ok=\"";
                out += &te("auth_logout_confirm_button");
                out += "\"><i class=\"fas fa-right-from-bracket\" aria-hidden=\"true\"></i>";
                out += &te("logout");
                out += "</a>";
            }
            out += "\n  </div>\n</div>\n\n<div class=\"menu-overlay\" id=\"menuOverlay\"></div>\n\n\n";
            if get(&l,"currentPage").as_str() == Some("home") {
                out += "\n<nav class=\"navbar qq1-13\">\n  <div class=\"qq1-2\">\n    <button class=\"qq1-14\" data-navbar-action=\"toggle-menu\"><i class=\"fas fa-bars\"></i></button>\n    <a href=\"/\" class=\"nav-brand brand-link sp1-4\" aria-label=\"";
                out += &esc(get(&l,"siteName"));
                out += "\"><picture><source srcset=\"/images/brand/bet420-wordmark.webp\" type=\"image/webp\"><img class=\"brand-logo brand-logo--nav\" src=\"/images/brand/bet420-wordmark.png\" width=\"720\" height=\"239\" alt=\"";
                out += &esc(get(&l,"siteName"));
                out += "\" decoding=\"async\"></picture></a>\n  </div>\n  <div class=\"qq1-2\">\n        \n\n    ";
                if truthy(user) {
                    out += "\n      <!-- User Elements -->\n      ";
                    out += "\n      <div class=\"nav-balance-box\">\n        <span class=\"nav-balance-currency\">৳</span>\n        <span class=\"js-balance\">";
                    out += &esc(&json!(locale_num(user.get("coins"), lang_v != Some("bn"))));
                    out += "</span>\n        ";
                    if !truthy(get(&l,"isAgentUser")) && sm_on("deposit") {
                        out += "\n        <a href=\"/payment/deposit\" class=\"nav-balance-add\" aria-label=\"";
                        out += &te("deposit");
                        out += "\"><i class=\"fas fa-plus\"></i></a>\n        ";
                    }
                    out += "\n      </div>\n      <button data-navbar-action=\"refresh-balance\" class=\"nav-refresh-btn\" id=\"refreshBtn\" aria-label=\"";
                    out += &te("refresh");
                    out += "\">\n        <i class=\"fas fa-sync-alt\"></i>\n      </button>\n\n      ";
                    out += "\n      ";
                    if sm_on("notifications") {
                        out += "\n      <a href=\"/notifications\" class=\"nav-icon-link\" aria-label=\"";
                        out += &te("sm_messages");
                        out += "\">\n        <i class=\"fas fa-envelope\" aria-hidden=\"true\"></i>\n        <span class=\"nav-count\" data-badge=\"inbox\" style=\"display:none;\"></span>\n      </a>\n      ";
                    }
                    out += "\n    ";
                } else {
                    out += "\n      <!-- Auth Buttons -->\n      <div class=\"qq1-16\">\n        <a href=\"/login\" class=\"nav-btn-auth nav-btn-login\">";
                    out += &te("login");
                    out += "</a>\n        <a href=\"/register\" class=\"nav-btn-auth nav-btn-register\">";
                    out += &te("register");
                    out += "</a>\n      </div>\n    ";
                }
                out += "\n  </div>\n</nav>\n";
            }
            out += "\n\n<script src=\"/js/views/partials-navbar.js\"></script>\n";
            out
        }
        "rules" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &esc(get(&l,"cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz86-1 { color: var(--text-muted); font-size: 12px; margin-bottom: 24px; }\n  .dz86-2 { color: var(--text-main); font-size: 14px; line-height: 1.8; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix86-1 { padding: 20px; padding-bottom: 100px; max-width: 700px; margin: 20px auto; border-radius: 15px; }\n  .ix86-2 { color: var(--text-accent); font-size: 24px; font-weight: 800; margin-bottom: 6px; }\n  .ix86-3 { color: var(--text-accent); font-size: 16px; margin: 20px 0 8px; }\n</style>\n\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n\n<div class=\"glass-card ix86-1\">\n  <h1 class=\"ix86-2\">";
            out += &te("rules_page_title");
            out += "</h1>\n  <p class=\"dz86-1\">";
            out += &te("rules_updated_date");
            out += "</p>\n\n  <div class=\"dz86-2\">\n    <h3 class=\"ix86-3\">";
            out += &te("rules_sec1_h");
            out += "</h3>\n    <p>";
            out += &te("rules_sec1_p");
            out += "</p>\n\n    <h3 class=\"ix86-3\">";
            out += &te("rules_sec2_h");
            out += "</h3>\n    <p>";
            out += &te("rules_sec2_p");
            out += "</p>\n\n    <h3 class=\"ix86-3\">";
            out += &te("rules_sec3_h");
            out += "</h3>\n    <p>";
            out += &te("rules_sec3_p");
            out += "</p>\n\n    <h3 class=\"ix86-3\">";
            out += &te("rules_sec4_h");
            out += "</h3>\n    <p>";
            out += &te("rules_sec4_p");
            out += "</p>\n  </div>\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n";
            out
        }
        "privacy" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &esc(get(&l,"cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz1-1 { color: var(--text-muted); font-size: 12px; margin-bottom: 24px; }\n  .dz1-2 { padding: 20px; line-height: 1.7; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix1-1 { padding: 16px; padding-bottom: 100px; max-width: 800px; margin: 0 auto; }\n  .ix1-2 { color: var(--text-accent); font-size: 24px; font-weight: 800; margin-bottom: 6px; }\n  .ix1-3 { color: var(--text-accent); font-size: 16px; margin: 20px 0 8px; }\n</style>\n\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n\n<div class=\"container ix1-1\">\n  <h1 class=\"ix1-2\">";
            out += &te("privacy_page_title");
            out += "</h1>\n  <p class=\"dz1-1\">";
            out += &te("privacy_updated_date");
            out += "</p>\n\n  <div class=\"glass-card dz1-2\">\n    <h3 class=\"ix1-3\">";
            out += &te("privacy_sec1_h");
            out += "</h3>\n    <p>";
            out += &te("privacy_sec1_p");
            out += "</p>\n\n    <h3 class=\"ix1-3\">";
            out += &te("privacy_sec2_h");
            out += "</h3>\n    <p>";
            out += &te("privacy_sec2_p");
            out += "</p>\n\n    <h3 class=\"ix1-3\">";
            out += &te("privacy_sec3_h");
            out += "</h3>\n    <p>";
            out += &te("privacy_sec3_p");
            out += "</p>\n\n    <h3 class=\"ix1-3\">";
            out += &te("privacy_sec4_h");
            out += "</h3>\n    <p>";
            out += &te("privacy_sec4_p");
            out += "</p>\n\n    <h3 class=\"ix1-3\">";
            out += &te("privacy_sec5_h");
            out += "</h3>\n    <p>";
            out += &te("privacy_sec5_p");
            out += "</p>\n  </div>\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n</body>\n</html>\n";
            out
        }
        "terms" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &esc(get(&l,"cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz101-1 { color: var(--text-muted); font-size: 12px; margin-bottom: 24px; }\n  .dz101-2 { color: var(--text-main); font-size: 14px; line-height: 1.8; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix101-1 { padding: 20px; padding-bottom: 100px; max-width: 700px; margin: 20px auto; border-radius: 15px; }\n  .ix101-2 { color: var(--text-accent); font-size: 24px; font-weight: 800; margin-bottom: 6px; }\n  .ix101-3 { color: var(--text-accent); font-size: 16px; margin: 20px 0 8px; }\n</style>\n\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n\n<div class=\"glass-card ix101-1\">\n  <h1 class=\"ix101-2\">";
            out += &te("terms_page_title");
            out += "</h1>\n  <p class=\"dz101-1\">";
            out += &te("terms_updated_date");
            out += "</p>\n\n  <div class=\"dz101-2\">\n    <h3 class=\"ix101-3\">";
            out += &te("terms_sec1_h");
            out += "</h3>\n    <p>";
            out += &te("terms_sec1_p");
            out += "</p>\n\n    <h3 class=\"ix101-3\">";
            out += &te("terms_sec2_h");
            out += "</h3>\n    <p>";
            out += &te("terms_sec2_p");
            out += "</p>\n\n    <h3 class=\"ix101-3\">";
            out += &te("terms_sec3_h");
            out += "</h3>\n    <p>";
            out += &te("terms_sec3_p");
            out += "</p>\n\n    <h3 class=\"ix101-3\">";
            out += &te("terms_sec4_h");
            out += "</h3>\n    <p>";
            out += &te("terms_sec4_p");
            out += "</p>\n\n    <h3 class=\"ix101-3\">";
            out += &te("terms_sec5_h");
            out += "</h3>\n    <p>";
            out += &te("terms_sec5_p");
            out += "</p>\n\n    <h3 class=\"ix101-3\">";
            out += &te("terms_sec6_h");
            out += "</h3>\n    <p>";
            out += &te("terms_sec6_p");
            out += "</p>\n  </div>\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n";
            out
        }
        "app-update" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &esc(get(&l,"cspNonce"));
            out += "\">\n  body .container.apd { max-width: 480px; margin: 0 auto; padding: 24px 16px 100px !important; text-align: center; }\n  .apd img { width: 96px; height: 96px; border-radius: 22px; }\n  .apd h1 { font-size: 20px; margin: 14px 0 6px; color: var(--text-main); }\n  .apd-sub { font-size: 14px; color: var(--text-muted); margin: 0 0 20px; }\n  .apd-btn { display: block; padding: 15px; border-radius: 12px; background: linear-gradient(90deg,#f59e0b,#fbbf24); color: #000; font-weight: 800; text-decoration: none; }\n  .apd-btn[aria-disabled] { opacity: .55; }\n</style>\n<div class=\"container apd\">\n  <img src=\"/icon-192.png\" alt=\"\" width=\"96\" height=\"96\">\n  <h1>";
            out += &te("app_name");
            out += "</h1>\n  <p class=\"apd-sub\">";
            out += &te("app_desc");
            out += "</p>\n  ";
            if truthy(get(&l,"release")) {
                out += "\n  <a class=\"apd-btn\" href=\"/app/bet420.apk?v=";
                out += &esc(get(get(&l,"release"),"version"));
                out += "\" download>📥 ";
                out += &te("app_download_android");
                out += "</a>\n  ";
            } else {
                out += "\n  <div class=\"apd-btn\" aria-disabled=\"true\">📥 ";
                out += &te("app_download_android");
                out += "</div>\n  <p class=\"apd-sub\">";
                out += &te("app_coming_soon");
                out += "</p>\n  ";
            }
            out += "\n  ";
            out += &render(root, "app-steps", locals_json, lang, stamp);
            out += "\n</div>\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n</body></html>\n";
            out
        }
        "reset-password" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &esc(get(&l,"cspNonce"));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz98-1 { min-height: 100vh; display: flex; align-items: center; justify-content: center; background: var(--bg-dark); }\n  .dz98-2 { width: 100%; max-width: 400px; padding: 1rem; }\n  .dz98-3 { width: 100%; justify-content: center; padding: 12px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im99-1 { justify-content: center; font-size: 1.2rem; }\n</style>\n\n<div class=\"dz98-1\">\n  <div class=\"dz98-2\">\n    <div class=\"card glass\">\n      <div class=\"card-header im99-1\">";
            out += &te("set_new_password_title");
            out += "</div>\n      <div class=\"card-body\">\n        ";
            out += &render(root, "flash", locals_json, lang, stamp);
            out += "\n        <form action=\"/reset-password/";
            out += &esc(get(&l,"token"));
            out += "\" method=\"POST\">\n          <div class=\"form-group\">\n            <label class=\"form-label\">";
            out += &te("new_password");
            out += "</label>\n            <input type=\"password\" name=\"password\" class=\"form-input\" placeholder=\"";
            out += &te("min_6_chars");
            out += "\" required minlength=\"8\">\n          </div>\n          <div class=\"form-group\">\n            <label class=\"form-label\">";
            out += &te("confirm_password_label");
            out += "</label>\n            <input type=\"password\" name=\"confirmPassword\" class=\"form-input\" placeholder=\"••••••••\" required minlength=\"8\">\n          </div>\n          <button type=\"submit\" class=\"btn btn-primary dz98-3\">";
            out += &te("save_password");
            out += "</button>\n        </form>\n      </div>\n    </div>\n  </div>\n</div>\n";
            out
        }
        "extra-faq" => {
            let mut out = render(root, "head", locals_json, lang, stamp);
out += "\n<style nonce=\"";
out += &(esc(get(&l,"cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz50-1 { color: var(--text-muted); }\n  .dz50-2 { margin-bottom: 12px; padding: 15px; }\n  .dz50-3 { margin-top: 8px; color: var(--text-muted); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im50-1 { padding-top: 20px; }\n  .im50-2 { margin-top: 8px; }\n</style>\n\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
out += "\n\n<div class=\"container im50-1\">\n  <h2>❓ ";
out += &(te("faq_heading"));
out += "</h2>\n  <p class=\"dz50-1\">";
out += &(te("faq_intro"));
out += "</p>\n\n  <div class=\"card dz50-2\">\n    <strong>💰 ";
out += &(te("faq_q_deposit"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_deposit"));
out += "</p>\n  </div>\n\n  <div class=\"card dz50-2\">\n    <strong>🏦 ";
out += &(te("faq_q_withdraw"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_withdraw"));
out += "</p>\n  </div>\n\n  <div class=\"card dz50-2\">\n    <strong>⏱️ ";
out += &(te("faq_q_timing"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_timing"));
out += "</p>\n  </div>\n\n  <div class=\"card dz50-2\">\n    <strong>🎁 ";
out += &(te("faq_q_daily_bonus"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_daily_bonus"));
out += "</p>\n  </div>\n\n  <div class=\"card dz50-2\">\n    <strong>🎮 ";
out += &(te("faq_q_winnings"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_winnings"));
out += "</p>\n  </div>\n\n  <div class=\"card dz50-2\">\n    <strong>🔒 ";
out += &(te("faq_q_security"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_security"));
out += "</p>\n  </div>\n\n  <div class=\"card dz50-2\">\n    <strong>💬 ";
out += &(te("faq_q_more_help"));
out += "</strong>\n    <p class=\"dz50-3\">";
out += &(te("faq_a_more_help"));
out += "</p>\n    <a href=\"/profile/chat\" class=\"btn btn-success btn-sm im50-2\">💬 ";
out += &(te("faq_live_chat"));
out += "</a>\n  </div>\n\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
out += "\n";
            out
        }

        "tickets-index" => {
            let events = get(&l, "events").as_array().cloned().unwrap_or_default();
            let mut out = render(root, "head", locals_json, lang, stamp);
out += "\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
out += "\n\n";
out += "\n<style nonce=\"";
out += &(esc(get(&l,"cspNonce")));
out += "\">\n  .tk-wrap { padding: 14px 12px 90px; }\n  .tk-title { font-size: 1.5rem; font-weight: 800; margin-bottom: 14px; }\n  .tk-card { display: block; text-decoration: none; background: var(--bg-card);\n    border: 1px solid var(--border-glass); border-radius: 14px;\n    overflow: hidden; margin-bottom: 12px; }\n  .tk-banner { width: 100%; aspect-ratio: 16/6; object-fit: cover; display: block; }\n  .tk-body { padding: 12px 14px; }\n  .tk-name { font-size: 15px; font-weight: 700; color: var(--text-main); }\n  .tk-sub { font-size: 12px; color: var(--text-muted); margin-top: 3px; }\n  .tk-row { display: flex; justify-content: space-between; align-items: center; margin-top: 10px; }\n  .tk-price { font-size: 14px; font-weight: 700; color: var(--gold); }\n  .tk-left { font-size: 11px; color: var(--text-muted); }\n  .tk-empty { text-align: center; padding: 48px 16px; color: var(--text-muted); font-size: 13px; }\n</style>\n\n<div class=\"tk-wrap\">\n  <div class=\"tk-title\">";
out += &(te("menu_tickets"));
out += "</div>\n\n  ";
            if events.is_empty() {
out += "\n    <div class=\"tk-empty\">";
out += &(te("tickets_no_events"));
out += "</div>\n  ";
            }
out += "\n\n  ";
            for e in &events {
out += "\n    <a class=\"tk-card\" href=\"/tickets/event/";
out += &(esc(get(e,"id")));
out += "\">\n      ";
                if truthy(get(e, "banner_url")) {
out += "<img class=\"tk-banner\" src=\"";
out += &(esc(get(e,"banner_url")));
out += "\" alt=\"\" aria-hidden=\"true\" loading=\"lazy\">";
                }
out += "\n      <div class=\"tk-body\">\n        <div class=\"tk-name\">";
out += &(esc(get(e,"title")));
out += "</div>\n        <div class=\"tk-sub\">\n          ";
out += &(esc(&json!(or(get(e,"competition"), ""))));
out += &(esc(&json!(if truthy(get(e,"competition")) && truthy(get(e,"venue")) { " · " } else { "" })));
out += &(esc(&json!(or(get(e,"venue"), ""))));
out += "\n        </div>\n        <div class=\"tk-sub\">";
out += &(esc(&json!(gb_datetime(e.get("event_date")))));
out += "</div>\n        <div class=\"tk-row\">\n          <span class=\"tk-price\">৳ ";
out += &(esc(&json!(locale_num(e.get("min_price"), true))));
out += "+</span>\n          <span class=\"tk-left\">";
out += &(esc(&json!(num_str(js_num(e.get("available"))))));
out += " ";
out += &(te("tickets_available"));
out += "</span>\n        </div>\n      </div>\n    </a>\n  ";
            }
out += "\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
out += "\n</body>\n</html>\n";
            out
        }

        "profile-feedback-page" => {
            let mut out = render(root, "head", locals_json, lang, stamp);
out += "\n<style nonce=\"";
out += &(esc(get(&l,"cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz79-1 { padding: 16px; padding-bottom: 100px; }\n  .dz79-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz79-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz79-4 { background: rgba(255,255,255,0.05); border-radius: 16px; padding: 20px; border: 1px solid rgba(255,255,255,0.1); }\n  .dz79-5 { display: flex; flex-direction: column; gap: 12px; }\n  .dz79-6 { color: var(--text-muted); font-size: 13px; display: block; margin-bottom: 6px; }\n  .dz79-7 { width: 100%; background: rgba(255,255,255,0.08); border: 1px solid rgba(255,255,255,0.15); border-radius: 8px; padding: 12px; color: var(--text-main); font-size: 14px; outline: none; resize: none; }\n  .dz79-8 { background: linear-gradient(90deg,#f59e0b,#fbbf24); color: #000; border: none; border-radius: 8px; padding: 12px; font-size: 16px; font-weight: bold; cursor: pointer; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im80-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n</style>\n\n<div class=\"container dz79-1\">\n  <div class=\"im80-1\">\n    <a class=\"dz79-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz79-3\">💬 ";
out += &(te("fb_page_title"));
out += "</h1>\n  </div>\n\n  ";
            out += &render(root, "flash", locals_json, lang, stamp);
out += "\n\n  <div class=\"dz79-4\">\n    <form class=\"dz79-5\" action=\"/profile/feedback\" method=\"POST\" id=\"feedback-form\">\n      <div>\n        <label class=\"dz79-6\">";
out += &(te("fb_label"));
out += "</label>\n        <textarea class=\"dz79-7\" name=\"message\" id=\"feedback-message\" required rows=\"6\" placeholder=\"";
out += &(te("fb_placeholder"));
out += "\"></textarea>\n      </div>\n      <button class=\"dz79-8\" type=\"submit\" id=\"feedback-submit\">\n        ";
out += &(te("prof_deposit"));
out += "\n      </button>\n    </form>\n  </div>\n</div>\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
out += "\n\n<script src=\"/js/content-filter.js\"></script>\n<script src=\"/js/views/profile-feedback.js\"></script>\n";
            out
        }

        "profile-app-download-page" => {
            let mut out = render(root, "head", locals_json, lang, stamp);
out += "\n<style nonce=\"";
out += &(esc(get(&l,"cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz81-1 { padding: 16px; padding-bottom: 100px; text-align: center; }\n  .dz81-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .dz81-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .dz81-4 { background: rgba(255,255,255,0.05); border-radius: 20px; padding: 40px 20px; border: 1px solid rgba(255,255,255,0.1); margin-top: 20px; }\n  .dz81-5 { color: var(--text-main); font-size: 18px; font-weight: bold; margin-bottom: 8px; }\n  .dz81-6 { color: var(--text-muted); font-size: 14px; margin-bottom: 24px; }\n  .dz81-7 { display: block; background: linear-gradient(90deg,#f59e0b,#fbbf24); opacity: 0.6; color: #000; padding: 14px; border-radius: 12px; font-weight: bold; margin-bottom: 12px; cursor: not-allowed; }\n  .dz81-9 { display: block; background: linear-gradient(90deg,#f59e0b,#fbbf24); color: #000; padding: 14px; border-radius: 12px; font-weight: bold; text-decoration: none; }\n  .dz81-8 { color: var(--text-muted); font-size: 12px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im82-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; text-align: left; }\n  .im82-2 { font-size: 64px; margin-bottom: 20px; }\n</style>\n\n<div class=\"container dz81-1\">\n  <div class=\"im82-1\">\n    <a class=\"dz81-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"dz81-3\">📱 ";
out += &(te("app_title"));
out += "</h1>\n  </div>\n\n  <div class=\"dz81-4\">\n    <div class=\"im82-2\">📲</div>\n    <div class=\"dz81-5\">";
out += &(te("app_name"));
out += "</div>\n    <div class=\"dz81-6\">";
out += &(te("app_desc"));
out += "</div>\n\n    ";
            if truthy(get(&l, "release")) {
out += "\n    <a class=\"dz81-9\" href=\"/app/bet420.apk?v=";
out += &(esc(get(get(&l,"release"),"version")));
out += "\" download>📥 ";
out += &(te("app_download_android"));
out += "</a>\n    ";
            } else {
out += "\n    <div class=\"dz81-7\" aria-disabled=\"true\">\n      📥 ";
out += &(te("app_download_android"));
out += "\n    </div>\n    <div class=\"dz81-8\">";
out += &(te("app_coming_soon"));
out += "</div>\n    ";
            }
out += "\n    ";
            out += &render(root, "app-steps", locals_json, lang, stamp);
out += "\n  </div>\n</div>\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
out += "\n";
            out
        }

        "news-detail" => {
            let article = get(&l, "article");
            let related = get(&l, "related").as_array().cloned().unwrap_or_default();
            let mut out = render(root, "head", locals_json, lang, stamp);
out += "\n<style nonce=\"";
out += &(esc(get(&l,"cspNonce")));
out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz103-1 { width: 100%; max-height: 400px; object-fit: cover; }\n  .dz103-2 { display: flex; gap: 1rem; font-size: .8rem; color: var(--muted); margin-bottom: 1.5rem; }\n  .dz103-3 { line-height: 1.8; color: var(--text); }\n  .dz103-4 { padding: 0; }\n  .dz103-5 { padding: 1rem; color: var(--muted); font-size: .9rem; }\n  .dz103-6 { display: block; padding: .75rem 1rem; border-bottom: 1px solid var(--border); text-decoration: none; color: var(--text); }\n  .dz103-7 { font-size: .75rem; color: var(--muted); margin-top: 3px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im104-1 { font-size: 1.6rem; font-weight: 800; margin-bottom: .75rem; }\n  .im104-2 { font-size: .85rem; font-weight: 600; }\n</style>\n\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
out += "\n<div class=\"container page\">\n  <div class=\"layout-main\">\n    <div>\n      <div class=\"card\">\n        ";
            if truthy(get(article, "image")) {
out += "\n          <img class=\"dz103-1\" src=\"";
out += &(esc(get(article,"image")));
out += "\" alt=\"\">\n        ";
            }
out += "\n        <div class=\"card-body\">\n          <h1 class=\"im104-1\">";
out += &(esc(get(article,"title")));
out += "</h1>\n          <div class=\"dz103-2\">\n            <span>📝 ";
out += &(esc(get(article,"author")));
out += "</span>\n            <span>👁️ ";
out += &(esc(get(article,"views")));
out += " ";
out += &(te("ui_views"));
out += "</span>\n            <span>📅 ";
out += &(esc(&json!(locale_day(article.get("created_at"), true))));
out += "</span>\n            <span>⚽ ";
out += &(esc(get(article,"sport")));
out += "</span>\n          </div>\n          <div class=\"dz103-3\">\n            ";
out += &(esc_html_q(get(article,"content")).replace("\n", "<br>"));
out += "\n          </div>\n        </div>\n      </div>\n    </div>\n    <div>\n      <div class=\"card\">\n        <div class=\"card-header\">📰 ";
out += &(te("ui_related_news"));
out += "</div>\n        <div class=\"card-body dz103-4\">\n          ";
            if related.is_empty() {
out += "\n            <p class=\"dz103-5\">";
out += &(te("ui_no_related_news"));
out += "</p>\n          ";
            }
out += "\n          ";
            for r in &related {
out += "\n            <a class=\"dz103-6\" href=\"/news/";
out += &(esc(get(r,"id")));
out += "\">\n              <div class=\"im104-2\">";
out += &(esc(get(r,"title")));
out += "</div>\n              <div class=\"dz103-7\">\n                ";
out += &(esc(&json!(locale_day(r.get("created_at"), true))));
out += "\n              </div>\n            </a>\n          ";
            }
out += "\n        </div>\n      </div>\n    </div>\n  </div>\n</div>\n</body></html>\n";
            out
        }

        "admin-role-edit" => {
            let role = get(&l, "role");
            let is_super = get(role, "key").as_str() == Some("super_admin");
            let mut body = String::new();
            body += "\n<div class=\"max-w-3xl mx-auto\">\n  <div class=\"flex items-center justify-between mb-5\">\n    <h1 class=\"text-xl font-bold u-text-1\">✏️ ";
            body += &esc_html_q(get(role, "name"));
            body += " <span class=\"text-sm font-normal u-text-2\">(";
            body += &esc_html_q(get(role, "key"));
            body += ")</span></h1>\n    <a href=\"/admin/roles\" class=\"text-sm u-text-2\"><i class=\"fas fa-arrow-left\"></i> ";
            body += &t("are_back");
            body += "\n  </div>\n\n  ";
            if is_super {
                body += "<div class=\"ui-alert ui-alert--warning mb-4\">\n    ⚠️ ";
                body += &t("are_super_note");
                body += "\n  </div>";
            }
            body += "\n\n  <form method=\"POST\" action=\"/admin/roles/";
            body += &text(get(role, "id"));
            body += "\" class=\"ui-card p-5\">\n    <div class=\"grid grid-cols-1 md:grid-cols-2 gap-3 mb-5\">\n      <div>\n        <label class=\"text-xs font-semibold u-text-2\">";
            body += &t("are_role_name");
            body += "</label>\n        <input type=\"text\" name=\"name\" value=\"";
            body += &esc_html_q(get(role, "name"));
            body += "\" ";
            if truthy(get(role, "is_system")) { body += "readonly"; }
            body += " class=\"ui-input w-full mt-1 ";
            if truthy(get(role, "is_system")) { body += "u-bg-subtle u-text-2"; }
            body += "\">\n      </div>\n      <div>\n        <label class=\"text-xs font-semibold u-text-2\">";
            body += &t("are_description");
            body += "</label>\n        <input type=\"text\" name=\"description\" value=\"";
            body += &esc_html_q(&json!(or(get(role, "description"), "")));
            body += "\" class=\"ui-input w-full mt-1\">\n      </div>\n    </div>\n\n    ";
            if let Some(groups) = get(&l, "permissionGroups").as_object() {
                for (group, perms) in groups {
                    body += "\n      <div class=\"mb-5\">\n        <p class=\"text-sm font-bold u-text-1 mb-2 border-b pb-1\">";
                    body += &esc_html_q(&json!(group));
                    body += "</p>\n        <div class=\"grid grid-cols-1 md:grid-cols-2 gap-2\">\n          ";
                    for p in perms.as_array().cloned().unwrap_or_default() {
                        body += "\n            <label class=\"flex items-center gap-2 text-sm py-1\">\n              <input type=\"checkbox\" name=\"perm_";
                        body += &text(get(&p, "key"));
                        body += "\" ";
                        if truthy(get(get(role, "permissions"), &text(get(&p, "key")))) || is_super { body += "checked"; }
                        body += " ";
                        if is_super { body += "disabled"; }
                        body += " class=\"w-4 h-4\">\n              <span>";
                        body += &esc_html_q(get(&p, "label"));
                        body += "</span>\n            </label>\n          ";
                    }
                    body += "\n        </div>\n      </div>\n    ";
                }
            }
            body += "\n\n    <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-check\"></i> ";
            body += &t("are_save");
            body += "</button>\n  </form>\n</div>\n";
            let title = format!("{}{}", t("ap5_edit_role"), text(get(role, "name")));
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "role-edit", "title": title, "active": "roles", "body": body}));
            format!("\n{out}\n")
        }
        "admin-activity" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "activity", "part": "open", "title": t("admin_title_activity_log"), "active": "activity", "pageHeader": {"phTitle": t("aac_title"), "phSubtitle": t("aac_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <form class=\"activity-filters\" method=\"GET\" action=\"/admin/activity\">\n        <div class=\"ui-filterbar__search\">\n          <i class=\"fas fa-search\"></i>\n          <input class=\"ui-input\" type=\"text\" name=\"q\" placeholder=\"";
            out += &(te("admin_search_admin_or_details"));
            out += "\" value=\"";
            out += &(esc(&json!(or(get(get(&l,"filters"),"q"), ""))));
            out += "\">\n        </div>\n        <select class=\"ui-select dz14-1\" name=\"action_type\" data-auto-submit>\n          <option value=\"\">";
            out += &(te("admin_filter_all_action_types"));
            out += "</option>\n          ";
            for action_type in get(&l,"actionTypes").as_array().cloned().unwrap_or_default() { let action_type = &action_type;
            out += "\n            <option value=\"";
            out += &(esc(action_type));
            out += "\" ";
            out += &(if strict_eq(get(&l,"filters").get("action_type"), Some(action_type)) { "selected".to_string() } else { String::new() });
            out += ">";
            out += &(esc(action_type));
            out += "</option>\n          ";
            }
            out += "\n        </select>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-filter\"></i> ";
            out += &(te("admin_btn_filter"));
            out += "</button>\n        <a class=\"ui-btn btn-secondary\" href=\"/admin/activity/export.csv?q=";
            out += &(esc(&json!(encode_uri(&or(get(get(&l,"filters"),"q"), "")))));
            out += "&action_type=";
            out += &(esc(&json!(encode_uri(&or(get(get(&l,"filters"),"action_type"), "")))));
            out += "\">\n          <i class=\"fas fa-download\"></i> ";
            out += &(te("admin_btn_export_csv"));
            out += "\n        </a>\n      </form>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_recent_activity"));
            out += "</div>\n        ";
            if get(&l,"logs").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n          ";
            for row in get(&l,"logs").as_array().cloned().unwrap_or_default() { let row = &row;
            out += "\n            <div class=\"log-row\">\n              <div class=\"log-icon\"><i class=\"fas fa-bolt\"></i></div>\n              <div class=\"dz14-2\">\n                <div class=\"dz14-3\">\n                  <span class=\"dz14-4\">@";
            out += &(esc(&json!(or(get(row,"admin_username"), "system"))));
            out += "</span>\n                  &nbsp;<span class=\"ui-badge ui-badge--warning dz14-5\">";
            out += &(esc(get(row,"action_type")));
            out += "</span>\n                </div>\n                <div class=\"dz14-6\">";
            out += &(esc(&json!(or(get(row,"details"), ""))));
            out += "</div>\n                <div class=\"dz14-7\">\n                  ";
            out += &(esc(&json!(if truthy(get(row,"created_at")) { if en { gb_datetime(row.get("created_at")) } else { locale_date(row.get("created_at"), false) } } else { String::new() })));
            out += " ";
            out += &(esc(&json!(if truthy(get(row,"ip_address")) { format!("· {}", text(get(row,"ip_address"))) } else { String::new() })));
            out += "\n                </div>\n              </div>\n            </div>\n          ";
            }
            out += "\n        ";
            } else {
            out += "\n          <div class=\"ui-empty\">";
            out += &(te("admin_empty_activity"));
            out += "</div>\n        ";
            }
            out += "\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-news" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "news", "part": "open", "title": t("admin_title_news"), "active": "news", "pageHeader": {"phTitle": t("anw_title"), "phSubtitle": t("anw_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div class=\"ui-card dz16-1\">\n        <div class=\"dz16-2\"><i class=\"fas fa-newspaper dz16-3\"></i> ";
            out += &(te("admin_news_add_heading"));
            out += "</div>\n        <form class=\"dz16-4\" method=\"POST\" action=\"/admin/news/add\">\n          <input class=\"ui-input\" type=\"text\" name=\"title\" placeholder=\"";
            out += &(te("admin_col_title"));
            out += "\" required>\n          <textarea class=\"ui-input\" name=\"content\" rows=\"4\" placeholder=\"";
            out += &(te("admin_col_details"));
            out += "\"></textarea>\n          <input class=\"ui-input\" type=\"text\" name=\"image_url\" placeholder=\"";
            out += &(te("admin_field_image_url_optional"));
            out += "\">\n          <input class=\"ui-input\" type=\"text\" name=\"sport\" placeholder=\"";
            out += &(te("admin_field_sport_optional"));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("admin_btn_post"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_news_all"));
            out += "</div>\n        ";
            if get(&l,"newsList").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n          ";
            for n in get(&l,"newsList").as_array().cloned().unwrap_or_default() { let n = &n;
            out += "\n            <div class=\"news-row\">\n              ";
            if truthy(get(n,"image_url")) {
            out += "<img alt=\"\" src=\"";
            out += &(esc(get(n,"image_url")));
            out += "\" data-img-fallback=\"hide\">";
            }
            out += "\n              <div class=\"dz16-5\">\n                <div class=\"dz16-6\">";
            out += &(esc(get(n,"title")));
            out += "</div>\n                <div class=\"dz16-7\">\n                  ";
            out += &(esc(&json!(or(get(n,"sport"), &t("anw_general")))));
            out += " · ";
            out += &(esc(&json!(or(get(n,"views"), "0"))));
            out += " ";
            out += &(te("anw_views"));
            out += " · ";
            out += &(esc(&json!(if truthy(get(n,"created_at")) { if en { gb_day(n.get("created_at")) } else { locale_day(n.get("created_at"), false) } } else { "—".into() })));
            out += "\n                </div>\n                <div class=\"dz16-8\">\n                  ";
            out += &(esc(&json!(slice120(&or(get(n,"content"), "")))));
            out += &(if utf16_len(&or(get(n,"content"), "")) > 120 { "...".to_string() } else { String::new() });
            out += "\n                </div>\n              </div>\n              <form method=\"POST\" action=\"/admin/news/";
            out += &(esc(get(n,"id")));
            out += "/delete\" data-confirm=\"";
            out += &(te("abk_delete_short"));
            out += "\">\n                <button class=\"ui-btn ui-btn--sm ui-btn--soft-danger\" type=\"submit\" aria-label=\"";
            out += &(te("admin_ui_delete"));
            out += "\" title=\"";
            out += &(te("admin_ui_delete"));
            out += "\"><i class=\"fas fa-trash\"></i></button>\n              </form>\n            </div>\n          ";
            }
            out += "\n        ";
            } else {
            out += "\n          <div class=\"ui-empty\">";
            out += &(te("admin_empty_news"));
            out += "</div>\n        ";
            }
            out += "\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-promotions" => {
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "promotions", "part": "open", "title": t("admin_title_promotions"), "active": "promotions", "pageHeader": {"phTitle": t("apr_title"), "phSubtitle": t("apr_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div class=\"ui-card dz20-1\">\n        <div class=\"dz20-2\"><i class=\"fas fa-plus-circle dz20-3\"></i> ";
            out += &(te("admin_promo_add_heading"));
            out += "</div>\n        <form class=\"dz20-4\" method=\"POST\" action=\"/admin/promotions/add\">\n          <input class=\"ui-input\" type=\"text\" name=\"title\" placeholder=\"";
            out += &(te("admin_field_banner_title_optional"));
            out += "\">\n          <input class=\"ui-input\" type=\"text\" name=\"image_url\" placeholder=\"";
            out += &(te("admin_field_image_url"));
            out += "\" required>\n          <input class=\"ui-input\" type=\"text\" name=\"link_url\" placeholder=\"";
            out += &(te("admin_field_click_link_optional"));
            out += "\">\n          <input class=\"ui-input\" type=\"number\" name=\"position\" placeholder=\"";
            out += &(te("admin_field_position_number"));
            out += "\" value=\"0\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("admin_btn_add"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"promo-grid\">\n        ";
            if get(&l,"promotions").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n          ";
            for p in get(&l,"promotions").as_array().cloned().unwrap_or_default() { let p = &p;
            out += "\n            <div class=\"ui-card promo-card\">\n              <img alt=\"\" src=\"";
            out += &(esc(get(p,"image_url")));
            out += "\" data-img-fallback=\"fade\">\n              <div class=\"promo-body\">\n                <div class=\"dz20-5\">";
            out += &(esc(&json!(or(get(p,"title"), &t("apr_no_title")))));
            out += "</div>\n                <div class=\"dz20-6\">";
            out += &(te("apr_position"));
            out += " ";
            out += &(esc(get(p,"position")));
            out += " · ";
            out += &(esc(&json!(if truthy(get(p,"active")) { t("tg_active") } else { t("snt_inactive") })));
            out += "</div>\n                <div class=\"promo-actions\">\n                  <form method=\"POST\" action=\"/admin/promotions/";
            out += &(esc(get(p,"id")));
            out += "/toggle\">\n                    <button class=\"ui-btn ui-btn--sm ";
            out += &(if truthy(get(p,"active")) { "ui-btn--soft-success".to_string() } else { String::new() });
            out += "\" type=\"submit\">";
            out += &(esc(&json!(if truthy(get(p,"active")) { t("tg_active") } else { t("snt_inactive") })));
            out += "</button>\n                  </form>\n                  <form method=\"POST\" action=\"/admin/promotions/";
            out += &(esc(get(p,"id")));
            out += "/delete\" data-confirm=\"";
            out += &(te("abk_delete_short"));
            out += "\">\n                    <button class=\"ui-btn ui-btn--sm ui-btn--soft-danger\" type=\"submit\"><i class=\"fas fa-trash\"></i></button>\n                  </form>\n                </div>\n              </div>\n            </div>\n          ";
            }
            out += "\n        ";
            } else {
            out += "\n          <div class=\"ui-empty dz20-7\">";
            out += &(te("admin_empty_promotions"));
            out += "</div>\n        ";
            }
            out += "\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-withdrawal-window" => {
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "withdrawal-window", "part": "open", "title": t("admin_withdrawal_window_title"), "active": "withdrawal-window", "pageHeader": {"phTitle": t("admin_withdrawal_window_title"), "phSubtitle": t("admin_withdrawal_window_subtitle")}}));
            out += "\n  \n    \n    \n      \n      \n\n      ";
            if truthy(get(&l,"state")) {
            out += "\n        <div class=\"ww-status ";
            out += &(if truthy(get(get(&l,"state"),"open")) { "ww-open".to_string() } else { "ww-closed".to_string() });
            out += "\" role=\"status\">\n          <b>\n            <i class=\"fas ";
            out += &(if truthy(get(get(&l,"state"),"open")) { "fa-lock-open".to_string() } else { "fa-lock".to_string() });
            out += "\"></i>\n            ";
            out += &(esc(&json!(if truthy(get(get(&l,"state"),"open")) { t("withdraw_window_status_open") } else { t("withdraw_window_status_closed") })));
            out += "\n          </b>\n          ";
            out += &(te("withdraw_window_current_time"));
            out += ": ";
            out += &(esc(&json!(or(get(get(&l,"state"),"nowText"), "—"))));
            out += " (";
            out += &(esc(get(get(&l,"state"),"timezone")));
            out += ")\n          ";
            if !truthy(get(get(&l,"state"),"open")) && truthy(get(get(&l,"state"),"reopensAtText")) {
            out += "\n            — ";
            out += &(te("withdraw_window_reopens_at"));
            out += " ";
            out += &(esc(get(get(&l,"state"),"reopensAtText")));
            out += "\n          ";
            }
            out += "\n        </div>\n      ";
            }
            out += "\n\n      <div class=\"ui-card dz45-1\">\n        <form method=\"POST\" action=\"/payment/admin/withdrawal-window\">\n          <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l,"csrfToken"), ""))));
            out += "\">\n\n          <div class=\"dz45-2\">\n            <i class=\"fas fa-toggle-on dz45-3\"></i> ";
            out += &(te("withdraw_window_mode_label"));
            out += "\n          </div>\n          <div class=\"ww-modes dz45-4\">\n            <label class=\"ww-mode\">\n              <input type=\"radio\" name=\"mode\" value=\"auto\" ";
            out += &(if !truthy(get(&l,"config")) || get(get(&l,"config"),"mode").as_str() == Some("auto") { "checked".to_string() } else { String::new() });
            out += ">\n              <span>";
            out += &(te("withdraw_window_mode_auto"));
            out += "\n                <small>";
            out += &(te("withdraw_window_mode_auto_hint"));
            out += "</small>\n              </span>\n            </label>\n            <label class=\"ww-mode\">\n              <input type=\"radio\" name=\"mode\" value=\"open\" ";
            out += &(if truthy(get(&l,"config")) && get(get(&l,"config"),"mode").as_str() == Some("open") { "checked".to_string() } else { String::new() });
            out += ">\n              <span>";
            out += &(te("withdraw_window_mode_open"));
            out += "\n                <small>";
            out += &(te("withdraw_window_mode_open_hint"));
            out += "</small>\n              </span>\n            </label>\n            <label class=\"ww-mode\">\n              <input type=\"radio\" name=\"mode\" value=\"closed\" ";
            out += &(if truthy(get(&l,"config")) && get(get(&l,"config"),"mode").as_str() == Some("closed") { "checked".to_string() } else { String::new() });
            out += ">\n              <span>";
            out += &(te("withdraw_window_mode_closed"));
            out += "\n                <small>";
            out += &(te("withdraw_window_mode_closed_hint"));
            out += "</small>\n              </span>\n            </label>\n          </div>\n\n          <div class=\"ww-grid\">\n            <div class=\"ww-field\">\n              <label for=\"wwStart\">";
            out += &(te("withdraw_window_start_label"));
            out += "</label>\n              <input class=\"ui-input ww-input\" id=\"wwStart\" type=\"time\" name=\"start\"\n                     value=\"";
            out += &(esc(&json!(if truthy(get(&l,"config")) { text(get(get(get(&l,"config"),"start"),"text")) } else { "23:00".into() })));
            out += "\" required>\n            </div>\n            <div class=\"ww-field\">\n              <label for=\"wwEnd\">";
            out += &(te("withdraw_window_end_label"));
            out += "</label>\n              <input class=\"ui-input ww-input\" id=\"wwEnd\" type=\"time\" name=\"end\"\n                     value=\"";
            out += &(esc(&json!(if truthy(get(&l,"config")) { text(get(get(get(&l,"config"),"end"),"text")) } else { "07:00".into() })));
            out += "\" required>\n            </div>\n            <div class=\"ww-field\">\n              <label for=\"wwTz\">";
            out += &(te("withdraw_window_timezone_label"));
            out += "</label>\n              <input class=\"ui-input ww-input\" id=\"wwTz\" type=\"text\" name=\"timezone\"\n                     value=\"";
            out += &(esc(&json!(if truthy(get(&l,"config")) { text(get(get(&l,"config"),"timezone")) } else { "Asia/Dhaka".into() })));
            out += "\" required>\n            </div>\n          </div>\n\n          <div class=\"dz45-5\">\n            <button class=\"ui-btn\" type=\"submit\"><i class=\"fas fa-save\"></i> ";
            out += &(te("save"));
            out += "</button>\n          </div>\n\n          <p class=\"ww-note\">";
            out += &(te("withdraw_window_note"));
            out += "</p>\n        </form>\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-vip-history" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "vip-history", "part": "open", "title": t("admin_title_vip_history"), "active": "vip", "pageHeader": {"phTitle": t("avh_title"), "phSubtitle": t("avh_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <a class=\"dz7-1\" href=\"/admin/vip\"><i class=\"fas fa-arrow-left\"></i> ";
            out += &(te("admin_back_to_vip"));
            out += "</a>\n\n      <div class=\"ui-card dz7-2\">\n        <div class=\"ui-card__head\">";
            out += &(te("viph_reward_history"));
            out += " (";
            out += &(te("viph_total_label"));
            out += " ";
            out += &(esc(get(get(&l,"rewardHistory"),"total")));
            out += ")</div>\n        <div class=\"dz7-3\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>";
            out += &(te("admin_col_user"));
            out += "</th><th>";
            out += &(te("admin_col_vip_level"));
            out += "</th><th>";
            out += &(te("admin_col_type"));
            out += "</th><th>";
            out += &(te("admin_col_amount"));
            out += "</th><th>";
            out += &(te("admin_col_description"));
            out += "</th><th>";
            out += &(te("admin_col_date"));
            out += "</th></tr></thead>\n            <tbody>\n              ";
            if get(get(&l,"rewardHistory"),"rows").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n                ";
            for r in get(get(&l,"rewardHistory"),"rows").as_array().cloned().unwrap_or_default() { let r = &r;
            out += "\n                  <tr>\n                    <td class=\"dz7-4\">@";
            out += &(esc(&json!(or(get(r,"username"), "N/A"))));
            out += "</td>\n                    <td>";
            out += &(esc(get(r,"vip_level")));
            out += "</td>\n                    <td><span class=\"ui-badge ui-badge--warning\">";
            out += &(esc(get(r,"reward_type")));
            out += "</span></td>\n                    <td class=\"dz7-5\">+";
            out += &(esc(&json!(locale_num(r.get("amount"), en))));
            out += "</td>\n                    <td class=\"dz7-6\">";
            out += &(esc(get(r,"description")));
            out += "</td>\n                    <td class=\"dz7-7\">";
            out += &(esc(&json!(if en { gb_datetime(r.get("created_at")) } else { locale_date(r.get("created_at"), false) })));
            out += "</td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td class=\"dz7-8\" colspan=\"6\">";
            out += &(te("admin_empty_records"));
            out += "</td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n        ";
            if js_num(get(&l,"rewardHistory").get("totalPages")) > 1.0 {
            out += "\n          <div class=\"dz7-9\">\n            ";
            for p in 1..=(js_num(get(&l,"rewardHistory").get("totalPages")) as i64) {
            out += "\n              <a href=\"/admin/vip/history?page=";
            out += &(p.to_string());
            out += "\" class=\"ui-pager__btn";
            out += &(if js_num(l.get("page")) == p as f64 { " is-current".to_string() } else { String::new() });
            out += "\"";
            out += &(if js_num(l.get("page")) == p as f64 { " aria-current=\"page\"".to_string() } else { String::new() });
            out += ">";
            out += &(p.to_string());
            out += "</a>\n            ";
            }
            out += "\n          </div>\n        ";
            }
            out += "\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(te("viph_upgrade_history"));
            out += " (";
            out += &(te("viph_total_label"));
            out += " ";
            out += &(esc(get(get(&l,"upgradeHistory"),"total")));
            out += ")</div>\n        <div class=\"dz7-3\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>";
            out += &(te("admin_col_user"));
            out += "</th><th>";
            out += &(te("admin_col_old_level"));
            out += "</th><th>";
            out += &(te("admin_col_new_level"));
            out += "</th><th>";
            out += &(te("admin_col_bonus"));
            out += "</th><th>";
            out += &(te("admin_col_turnover_at_upgrade"));
            out += "</th><th>";
            out += &(te("admin_col_date"));
            out += "</th></tr></thead>\n            <tbody>\n              ";
            if get(get(&l,"upgradeHistory"),"rows").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n                ";
            for u in get(get(&l,"upgradeHistory"),"rows").as_array().cloned().unwrap_or_default() { let u = &u;
            out += "\n                  <tr>\n                    <td class=\"dz7-4\">@";
            out += &(esc(&json!(or(get(u,"username"), "N/A"))));
            out += "</td>\n                    <td>";
            out += &(esc(get(u,"from_level")));
            out += "</td>\n                    <td><span class=\"ui-badge ui-badge--success\">";
            out += &(esc(get(u,"to_level")));
            out += "</span></td>\n                    <td class=\"dz7-5\">+";
            out += &(esc(&json!(locale_num(u.get("bonus"), en))));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(locale_num(u.get("total_turnover_at_upgrade"), en))));
            out += "</td>\n                    <td class=\"dz7-7\">";
            out += &(esc(&json!(if en { gb_datetime(u.get("created_at")) } else { locale_date(u.get("created_at"), false) })));
            out += "</td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td class=\"dz7-8\" colspan=\"6\">";
            out += &(te("admin_empty_records"));
            out += "</td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-queues" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "queues", "part": "open", "title": t("admin_title_queues"), "active": "queues", "pageHeader": {"phTitle": "Queue Dashboard", "phSubtitle": t("aqu_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div id=\"redisBanner\" class=\"redis-banner ";
            out += &(if truthy(get(get(&l,"health"),"redisConnected")) { "up".to_string() } else { "down".to_string() });
            out += "\">\n        <i class=\"fas ";
            out += &(if truthy(get(get(&l,"health"),"redisConnected")) { "fa-check-circle".to_string() } else { "fa-triangle-exclamation".to_string() });
            out += "\"></i>\n        <span id=\"redisBannerText\">\n          ";
            out += &(esc(&json!(if truthy(get(get(&l,"health"),"redisConnected")) { t("aqu_redis_ok") } else { t("aqu_redis_off") })));
            out += "\n        </span>\n      </div>\n\n      <div class=\"queue-grid\" id=\"queueGrid\">\n        ";
            for q in get(get(&l,"health"),"queues").as_array().cloned().unwrap_or_default() { let q = &q;
            out += "\n          <div class=\"queue-card\">\n            <div class=\"queue-card-head\">\n              <div class=\"queue-card-name\"><i class=\"fas fa-layer-group dz10-1\"></i>";
            out += &(esc(&json!(js_replace(&text(get(q,"name")), "-", " "))));
            out += "</div>\n              ";
            if truthy(get(q,"paused")) {
            out += "<span class=\"ui-badge ui-badge--warning\">";
            out += &(te("admin_status_paused"));
            out += "</span>";
            }
            out += "\n            </div>\n            <div class=\"queue-stat-row\">\n              <div class=\"queue-stat waiting\"><div class=\"queue-stat-num\">";
            out += &(esc(&json!(or(get(get(q,"counts"),"waiting"), "0"))));
            out += "</div><div class=\"queue-stat-label\">";
            out += &(te("admin_status_waiting"));
            out += "</div></div>\n              <div class=\"queue-stat active\"><div class=\"queue-stat-num\">";
            out += &(esc(&json!(or(get(get(q,"counts"),"active"), "0"))));
            out += "</div><div class=\"queue-stat-label\">";
            out += &(te("admin_status_active"));
            out += "</div></div>\n              <div class=\"queue-stat delayed\"><div class=\"queue-stat-num\">";
            out += &(esc(&json!(or(get(get(q,"counts"),"delayed"), "0"))));
            out += "</div><div class=\"queue-stat-label\">";
            out += &(te("admin_status_delayed"));
            out += "</div></div>\n              <div class=\"queue-stat completed\"><div class=\"queue-stat-num\">";
            out += &(esc(&json!(or(get(get(q,"counts"),"completed"), "0"))));
            out += "</div><div class=\"queue-stat-label\">";
            out += &(te("admin_status_done"));
            out += "</div></div>\n              <div class=\"queue-stat failed\"><div class=\"queue-stat-num\">";
            out += &(esc(&json!(or(get(get(q,"counts"),"failed"), "0"))));
            out += "</div><div class=\"queue-stat-label\">";
            out += &(te("admin_status_failed"));
            out += "</div></div>\n            </div>\n          </div>\n        ";
            }
            out += "\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">\n          <i class=\"fas fa-skull-crossbones dz10-2\"></i>\n          ";
            out += &(te("aqu_dlq"));
            out += " (";
            out += &(get(&l,"deadLetterJobs").as_array().map_or(0, |a| a.len()).to_string());
            out += ")\n        </div>\n        ";
            if get(&l,"deadLetterJobs").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n          <div class=\"dz10-3\">\n            <table class=\"ui-table ui-table--cards\">\n              <thead>\n                <tr>\n                  <th>";
            out += &(te("admin_col_queue"));
            out += "</th><th>";
            out += &(te("admin_col_job"));
            out += "</th><th>";
            out += &(te("admin_col_data"));
            out += "</th><th>";
            out += &(te("admin_col_reason"));
            out += "</th><th>";
            out += &(te("admin_col_attempts"));
            out += "</th><th>";
            out += &(te("admin_col_time"));
            out += "</th><th>";
            out += &(te("admin_col_action"));
            out += "</th>\n                </tr>\n              </thead>\n              <tbody id=\"dlqTableBody\">\n                ";
            for j in get(&l,"deadLetterJobs").as_array().cloned().unwrap_or_default() { let j = &j;
            out += "\n                  <tr id=\"dlq-row-";
            out += &(esc(get(j,"id")));
            out += "\">\n                    <td><span class=\"ui-badge ui-badge--warning\">";
            out += &(esc(get(j,"queue_name")));
            out += "</span></td>\n                    <td>";
            out += &(esc(get(j,"job_name")));
            out += "</td>\n                    <td class=\"dlq-data\">";
            out += &(esc(&json!(match j.get("job_data") { None => String::new(), Some(v) => v.to_string() })));
            out += "</td>\n                    <td class=\"dlq-reason\">";
            out += &(esc(&json!(slice120(&or(get(j,"failed_reason"), "")))));
            out += "</td>\n                    <td>";
            out += &(esc(get(j,"attempts_made")));
            out += "</td>\n                    <td class=\"dz10-4\">";
            out += &(esc(&json!(if en { gb_datetime(j.get("created_at")) } else { locale_date(j.get("created_at"), false) })));
            out += "</td>\n                    <td>\n                      <button class=\"ui-btn ui-btn--sm ui-btn--soft-success\" data-dlq-retry=\"";
            out += &(esc(get(j,"id")));
            out += "\"><i class=\"fas fa-redo\"></i> ";
            out += &(te("admin_btn_retry"));
            out += "</button>\n                      <button class=\"ui-btn ui-btn--sm ui-btn--soft-danger\" data-dlq-delete=\"";
            out += &(esc(get(j,"id")));
            out += "\"><i class=\"fas fa-trash\"></i></button>\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              </tbody>\n            </table>\n          </div>\n        ";
            } else {
            out += "\n          <div class=\"ui-empty\"><i class=\"fas fa-circle-check dz10-5\"></i>";
            out += &(te("admin_empty_dlq"));
            out += "</div>\n        ";
            }
            out += "\n      </div>\n    \n  \n\n  <script src=\"/js/views/admin-queues.js\"></script>\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-bonuses" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "bonuses", "part": "open", "title": t("admin_title_bonuses"), "active": "bonuses", "pageHeader": {"phTitle": t("abo_title"), "phSubtitle": t("abo_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div class=\"u-grid u-grid--kpi dz19-1\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_active"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz19-2\">";
            out += &(esc(&json!(or(get(get(&l,"stats"),"active"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_completed"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz19-3\">";
            out += &(esc(&json!(or(get(get(&l,"stats"),"completed"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_btn_cancel"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz19-4\">";
            out += &(esc(&json!(or(get(get(&l,"stats"),"cancelled"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_stat_active_bonus_amount"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(or(get(get(&l,"stats"),"total_active_amount"), "0"))));
            out += "</div></div>\n      </div>\n\n      <div class=\"ui-card dz19-5\">\n        <div class=\"dz19-6\"><i class=\"fas fa-gift dz19-2\"></i> ";
            out += &(te("admin_bonus_grant_heading"));
            out += "</div>\n        <form class=\"dz19-7\" method=\"POST\" action=\"/admin/bonuses/add\">\n          <input class=\"ui-input\" type=\"text\" name=\"username\" placeholder=\"";
            out += &(te("admin_col_username"));
            out += "\" required>\n          <select class=\"ui-select\" name=\"bonus_type\" required>\n            <option value=\"deposit\">";
            out += &(te("admin_bonus_type_deposit"));
            out += "</option>\n            <option value=\"signup\">";
            out += &(te("admin_bonus_type_signup"));
            out += "</option>\n            <option value=\"referral\">";
            out += &(te("admin_bonus_type_referral"));
            out += "</option>\n            <option value=\"special\">";
            out += &(te("admin_bonus_type_special"));
            out += "</option>\n          </select>\n          <input class=\"ui-input\" type=\"number\" name=\"bonus_amount\" placeholder=\"";
            out += &(te("admin_field_bonus_amount_coins"));
            out += "\" required>\n          <input class=\"ui-input\" type=\"number\" name=\"sports_required\" placeholder=\"";
            out += &(te("admin_field_sports_turnover_req"));
            out += "\">\n          <input class=\"ui-input\" type=\"number\" name=\"casino_required\" placeholder=\"";
            out += &(te("admin_field_casino_turnover_req"));
            out += "\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("admin_bonus_grant_btn"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_bonus_all"));
            out += "</div>\n        <div class=\"dz19-8\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>";
            out += &(te("admin_col_user"));
            out += "</th><th>";
            out += &(te("admin_col_type"));
            out += "</th><th>";
            out += &(te("admin_col_amount"));
            out += "</th><th>";
            out += &(te("admin_col_turnover_sports_casino"));
            out += "</th><th>";
            out += &(te("admin_col_status"));
            out += "</th><th>";
            out += &(te("admin_col_date"));
            out += "</th><th class=\"dz19-9\">";
            out += &(te("admin_col_action"));
            out += "</th></tr></thead>\n            <tbody>\n              ";
            if get(&l,"bonuses").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n                ";
            for b in get(&l,"bonuses").as_array().cloned().unwrap_or_default() { let b = &b;
            out += "\n                  <tr>\n                    <td class=\"dz19-10\">@";
            out += &(esc(&json!(or(get(b,"username"), "N/A"))));
            out += "</td>\n                    <td>";
            out += &(esc(get(b,"bonus_type")));
            out += "</td>\n                    <td>";
            out += &(esc(get(b,"bonus_amount")));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(or(get(b,"sports_done"), "0"))));
            out += "/";
            out += &(esc(&json!(or(get(b,"sports_required"), "0"))));
            out += " · ";
            out += &(esc(&json!(or(get(b,"casino_done"), "0"))));
            out += "/";
            out += &(esc(&json!(or(get(b,"casino_required"), "0"))));
            out += "</td>\n                    <td>\n                      ";
            if get(b,"status").as_str() == Some("active") {
            out += "<span class=\"ui-badge ui-badge--warning\">";
            out += &(te("admin_status_active"));
            out += "</span>\n                      ";
            } else if get(b,"status").as_str() == Some("completed") {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_status_completed"));
            out += "</span>\n                      ";
            } else {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &(te("admin_btn_cancel"));
            out += "</span>";
            }
            out += "\n                    </td>\n                    <td>";
            out += &(esc(&json!(if truthy(get(b,"created_at")) { if en { gb_day(b.get("created_at")) } else { locale_day(b.get("created_at"), false) } } else { "—".into() })));
            out += "</td>\n                    <td class=\"dz19-9\">\n                      ";
            if get(b,"status").as_str() == Some("active") {
            out += "\n                        <form method=\"POST\" action=\"/admin/bonuses/";
            out += &(esc(get(b,"id")));
            out += "/cancel\" data-confirm=\"";
            out += &(te("abo_cancel_confirm"));
            out += "\">\n                          <button class=\"ui-btn ui-btn--sm ui-btn--soft-danger\" type=\"submit\">";
            out += &(te("admin_btn_cancel"));
            out += "</button>\n                        </form>\n                      ";
            }
            out += "\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"7\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_bonuses"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-login" => {
            let mut out = String::new();
            out += &auth_shell(root, &l, lang, stamp, json!({"part": "open", "authTitle": t("admin_title_login"), "authIcon": "fa-user-shield", "authHeading": t("admin_login_welcome"), "authText": t("admin_login_subtitle")}));
            out += "\n\n      ";
            if truthy(get(&l,"error")) {
            out += "\n      <div class=\"ui-alert ui-alert--danger u-mb-0\" role=\"alert\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>";
            out += &(esc(get(&l,"error")));
            out += "</span></div>\n      ";
            }
            out += "\n\n      <form action=\"/admin/login\" method=\"POST\" class=\"adm-auth__form\">\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"loginUser\">";
            out += &(te("admin_login_user_or_email"));
            out += "</label>\n          <div class=\"adm-auth__input-icon\">\n            <i class=\"fas fa-user\" aria-hidden=\"true\"></i>\n            <input id=\"loginUser\" class=\"ui-input\" type=\"text\" name=\"username\" autocapitalize=\"none\" autocorrect=\"off\" spellcheck=\"false\"\n                   autocomplete=\"username\" required placeholder=\"";
            out += &(te("admin_ph_enter_user_or_email"));
            out += "\"\n                   value=\"";
            out += &(esc(get(&l,"username")));
            out += "\">\n          </div>\n        </div>\n\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"password\">";
            out += &(te("admin_col_password"));
            out += "</label>\n          <div class=\"adm-auth__input-icon\">\n            <i class=\"fas fa-lock\" aria-hidden=\"true\"></i>\n            <input id=\"password\" class=\"ui-input ui-input--trail\" type=\"password\" name=\"password\" autocomplete=\"current-password\" required\n                   placeholder=\"";
            out += &(te("admin_ph_enter_password"));
            out += "\">\n            <button type=\"button\" class=\"ui-btn ui-btn--ghost ui-btn--icon adm-auth__eye\" data-toggle-password aria-label=\"";
            out += &(te("aui_js_show"));
            out += "\">\n              <i class=\"fas fa-eye\" id=\"toggleIcon\" aria-hidden=\"true\"></i>\n            </button>\n          </div>\n        </div>\n\n        <div class=\"adm-auth__row\">\n          <label class=\"adm-auth__check\"><input type=\"checkbox\" name=\"remember\"><span>";
            out += &(te("admin_login_remember"));
            out += "</span></label>\n          <span title=\"";
            out += &(te("admin_login_reset_hint"));
            out += "\">";
            out += &(te("admin_login_forgot"));
            out += "</span>\n        </div>\n\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\" data-ui-busy>\n          <i class=\"fas fa-right-to-bracket\" aria-hidden=\"true\"></i><span>";
            out += &(te("admin_login_submit"));
            out += "</span>\n        </button>\n      </form>\n\n";
            out += &auth_shell(root, &l, lang, stamp, json!({"part": "close", "authScripts": ["/js/views/admin-login.js"]}));
            out += "\n";
            out
        }
        "admin-2fa-setup" => {
            let mut out = String::new();
            out += &auth_shell(root, &l, lang, stamp, json!({"part": "open", "authTitle": t("admin_title_2fa_setup"), "authIcon": "fa-qrcode", "authHeading": t("admin_2fa_heading"), "authText": t("admin_2fa_subheading")}));
            out += "\n\n      ";
            if truthy(get(&l,"error")) {
            out += "\n      <div class=\"ui-alert ui-alert--danger u-mb-0\" role=\"alert\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>";
            out += &(esc(get(&l,"error")));
            out += "</span></div>\n      ";
            }
            out += "\n      ";
            if truthy(get(&l,"mandatory")) {
            out += "\n      <div class=\"ui-alert ui-alert--warning u-mb-0\"><i class=\"fas fa-shield-halved\" aria-hidden=\"true\"></i><span>";
            out += &(te("admin_2fa_mandatory_note"));
            out += "</span></div>\n      ";
            }
            out += "\n\n      ";
            if truthy(get(&l,"alreadyEnabled")) {
            out += "\n      <div class=\"ui-alert ui-alert--success u-mb-0\"><i class=\"fas fa-user-shield\" aria-hidden=\"true\"></i><span>";
            out += &(te("admin_2fa_currently_on"));
            out += "</span></div>\n      <form action=\"/admin/2fa/disable\" method=\"POST\" class=\"adm-auth__form\">\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l,"csrfToken"), ""))));
            out += "\">\n        <p class=\"adm-auth__text\">";
            out += &(te("admin_2fa_disable_prompt"));
            out += "</p>\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"disPassword\">";
            out += &(te("admin_col_password"));
            out += "</label>\n          <input id=\"disPassword\" class=\"ui-input\" type=\"password\" name=\"password\" required autocomplete=\"current-password\">\n        </div>\n        <div class=\"ui-field\">\n          <label class=\"ui-label\" for=\"disToken\">";
            out += &(te("admin_2fa_code_or_backup"));
            out += "</label>\n          <input id=\"disToken\" class=\"ui-input adm-auth__otp\" type=\"text\" name=\"token\" maxlength=\"20\" required placeholder=\"";
            out += &(te("a2f_code_placeholder"));
            out += "\">\n        </div>\n        <button type=\"submit\" class=\"ui-btn ui-btn--danger ui-btn--block\" data-confirm=\"";
            out += &(te("a2f_disable_confirm"));
            out += "\" data-confirm-danger>\n          <i class=\"fas fa-lock-open\" aria-hidden=\"true\"></i><span>";
            out += &(te("admin_2fa_disable_btn"));
            out += "</span>\n        </button>\n      </form>\n      ";
            } else {
            out += "\n      <p class=\"adm-auth__text u-center\">";
            out += &(te("admin_2fa_step1"));
            out += "</p>\n      ";
            if truthy(get(&l,"qrDataUrl")) {
            out += "\n      <div class=\"adm-auth__qr\"><img alt=\"";
            out += &(te("admin_2fa_qr_alt"));
            out += "\" width=\"192\" height=\"192\" src=\"";
            out += &(esc(get(&l,"qrDataUrl")));
            out += "\"></div>\n      ";
            }
            out += "\n      ";
            if truthy(get(&l,"base32")) {
            out += "\n      <div class=\"adm-auth__secret\"><span class=\"u-small u-text-2\">";
            out += &(te("admin_2fa_manual_key"));
            out += "</span><code data-totp-secret>";
            out += &(esc(get(&l,"base32")));
            out += "</code></div>\n      ";
            }
            out += "\n      <form action=\"";
            out += &(esc(&json!(or(get(&l,"formAction"), "/admin/2fa/setup/verify"))));
            out += "\" method=\"POST\" class=\"adm-auth__form\">\n        <input type=\"hidden\" name=\"_csrf\" value=\"";
            out += &(esc(&json!(or(get(&l,"csrfToken"), ""))));
            out += "\">\n        <label class=\"ui-label\" for=\"setupToken\">";
            out += &(te("admin_2fa_step2"));
            out += "</label>\n        <input id=\"setupToken\" class=\"ui-input adm-auth__otp\" type=\"text\" name=\"token\" maxlength=\"6\" inputmode=\"numeric\" pattern=\"[0-9]*\" required autofocus\n               autocomplete=\"one-time-code\" placeholder=\"······\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--block ui-btn--lg\" data-ui-busy>\n          <i class=\"fas fa-check\" aria-hidden=\"true\"></i><span>";
            out += &(te("admin_2fa_enable_btn"));
            out += "</span>\n        </button>\n      </form>\n      ";
            }
            out += "\n\n      <a href=\"/admin/settings\" class=\"adm-auth__link\">";
            out += &(te("admin_2fa_back_settings"));
            out += "</a>\n\n";
            out += &auth_shell(root, &l, lang, stamp, json!({"part": "close"}));
            out += "\n";
            out
        }
        "forgot-password" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz87-1 { min-height: 100vh; display: flex; align-items: center; justify-content: center; background: var(--bg-dark); }\n  .dz87-2 { width: 100%; max-width: 400px; padding: 1rem; }\n  .dz87-3 { text-align: center; padding: 1rem 0; }\n  .dz87-4 { color: var(--text-muted); font-size: .92rem; line-height: 1.6; }\n  .dz87-5 { color: var(--text-muted); font-size: .88rem; margin-bottom: 1rem; }\n  .dz87-6 { width: 100%; justify-content: center; padding: 12px; }\n  .dz87-7 { text-align: center; margin-top: 1rem; color: var(--text-muted); font-size: .9rem; }\n  .dz87-8 { color: var(--secondary); }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im88-1 { justify-content: center; font-size: 1.2rem; }\n  .im88-2 { font-size: 2.2rem; margin-bottom: .5rem; }\n  .im88-3 { position: absolute; left: -9999px; height: 0; overflow: hidden; }\n</style>\n\n<div class=\"dz87-1\">\n  <div class=\"dz87-2\">\n    <div class=\"card glass\">\n      <div class=\"card-header im88-1\">";
            out += &(te("password_reset_title"));
            out += "</div>\n      <div class=\"card-body\">\n        ";
            out += &render(root, "flash", locals_json, lang, stamp);
            out += "\n\n        <p class=\"dz87-5\">\n          ";
            out += &(te("password_reset_intro_direct"));
            out += "\n        </p>\n        <form action=\"/forgot-password\" method=\"POST\" autocomplete=\"off\">\n          ";
            out += "\n          <input type=\"hidden\" name=\"form_rendered_at\" value=\"";
            out += &(esc(&json!(if truthy(get(&l,"formRenderedAt")) { text(get(&l,"formRenderedAt")) } else { format!("{}", now_ms() as i64) })));
            out += "\">\n\n          <!-- হানিপট — বট ডিটেকশন (ব্যাকএন্ড এই ফিল্ড চেক করে) -->\n          <div class=\"auth-honeypot im88-3\" aria-hidden=\"true\">\n            <label for=\"website\">Website</label>\n            <input type=\"text\" id=\"website\" name=\"website\" tabindex=\"-1\" autocomplete=\"off\">\n          </div>\n\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"identifier\">";
            out += &(te("reset_identifier_label"));
            out += "</label>\n            <input type=\"text\" id=\"identifier\" name=\"identifier\" class=\"form-input\" placeholder=\"";
            out += &(te("reset_identifier_placeholder"));
            out += "\"\n                   autocomplete=\"username\" autocapitalize=\"none\" spellcheck=\"false\" maxlength=\"254\" required>\n          </div>\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"password\">";
            out += &(te("new_password"));
            out += "</label>\n            <input type=\"password\" id=\"password\" name=\"password\" class=\"form-input\" placeholder=\"";
            out += &(te("min_8_chars"));
            out += "\"\n                   autocomplete=\"new-password\" required minlength=\"8\">\n          </div>\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"confirmPassword\">";
            out += &(te("confirm_password_label"));
            out += "</label>\n            <input type=\"password\" id=\"confirmPassword\" name=\"confirmPassword\" class=\"form-input\" placeholder=\"••••••••\"\n                   autocomplete=\"new-password\" required minlength=\"8\">\n          </div>\n          ";
            if truthy(get(&l,"captcha")) {
            out += "\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"captcha_answer\">";
            out += &(te("captcha_verify"));
            out += " ";
            out += &(esc(get(get(&l,"captcha"),"question")));
            out += "</label>\n            <input type=\"text\" id=\"captcha_answer\" name=\"captcha_answer\" class=\"form-input\"\n                   placeholder=\"";
            out += &(te("captcha_answer_placeholder"));
            out += "\" inputmode=\"numeric\" autocomplete=\"off\" required>\n          </div>\n          ";
            }
            out += "\n\n          <button type=\"submit\" class=\"btn btn-primary dz87-6\">";
            out += &(te("save_password"));
            out += "</button>\n        </form>\n\n        <p class=\"dz87-7\">\n          <a class=\"dz87-8\" href=\"/reset-password/code\">";
            out += &(te("reset_have_code_link"));
            out += "</a> · <a class=\"dz87-8\" href=\"/login\">";
            out += &(te("back_to_login"));
            out += "</a>\n        </p>\n      </div>\n    </div>\n  </div>\n</div>\n";
            out
        }
        "tickets-my-tickets" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .mt-wrap { padding: 14px 12px 90px; }\n  .mt-title { font-size: 1.3rem; font-weight: 800; margin-bottom: 14px; }\n  .mt-order { background: var(--bg-card); border: 1px solid var(--border-glass);\n    border-radius: 14px; padding: 14px 16px; margin-bottom: 12px; }\n  .mt-name { font-weight: 700; font-size: 14px; color: var(--text-main); }\n  .mt-meta { font-size: 12px; color: var(--text-muted); margin-top: 3px; }\n  .mt-status { display: inline-block; font-size: 10px; padding: 2px 8px; border-radius: 999px;\n    border: 1px solid var(--border-glass); color: var(--text-muted); margin-top: 8px; }\n  .mt-tickets { display: flex; gap: 10px; flex-wrap: wrap; margin-top: 12px; }\n  .mt-ticket { text-align: center; }\n  .mt-ticket img { width: 110px; height: 110px; border-radius: 8px; background: #fff; }\n  .mt-code { font-size: 10px; color: var(--text-muted); margin-top: 4px; font-family: monospace; }\n  .mt-used { font-size: 10px; color: #ff6b6b; }\n  .mt-empty { text-align: center; padding: 48px 16px; color: var(--text-muted); font-size: 13px; }\n</style>\n\n<div class=\"mt-wrap\">\n  <div class=\"mt-title\">";
            out += &(esc(&json!(t("tickets_my_tickets"))));
            out += "</div>\n\n  ";
            if get(&l,"orders").as_array().map_or(0, |a| a.len()) == 0 {
            out += "\n    <div class=\"mt-empty\">";
            out += &(esc(&json!(t("tickets_none_yet"))));
            out += "</div>\n  ";
            }
            out += "\n\n  ";
            for o in get(&l,"orders").as_array().cloned().unwrap_or_default() { let o = &o;
            out += "\n    <div class=\"mt-order\">\n      <div class=\"mt-name\">";
            out += &(esc(get(o,"title")));
            out += "</div>\n      <div class=\"mt-meta\">";
            out += &(esc(&json!(or(get(o,"venue"), ""))));
            out += " · ";
            out += &(esc(&json!(gb_datetime(o.get("event_date")))));
            out += "</div>\n      <div class=\"mt-meta\">";
            out += &(esc(get(o,"category_name")));
            out += " × ";
            out += &(esc(get(o,"qty")));
            out += " · ৳ ";
            out += &(esc(&json!(locale_num(o.get("total"), true))));
            out += "</div>\n      <div class=\"mt-meta\">#";
            out += &(esc(get(o,"order_ref")));
            out += "</div>\n      <span class=\"mt-status\">";
            out += &(esc(get(o,"status")));
            out += "</span>\n\n      ";
            if get(o,"tickets").as_array().is_some_and(|a| !a.is_empty()) {
            out += "\n        <div class=\"mt-tickets\">\n          ";
            for tk in get(o,"tickets").as_array().cloned().unwrap_or_default() { let tk = &tk;
            out += "\n            <div class=\"mt-ticket\">\n              ";
            if truthy(get(tk,"qr")) {
            out += "<img src=\"";
            out += &(esc(get(tk,"qr")));
            out += "\" alt=\"\" aria-hidden=\"true\">";
            }
            out += "\n              <div class=\"mt-code\">";
            out += &(esc(get(tk,"code")));
            out += "</div>\n              ";
            if get(tk,"status").as_str() != Some("valid") {
            out += "<div class=\"mt-used\">";
            out += &(esc(get(tk,"status")));
            out += "</div>";
            }
            out += "\n            </div>\n          ";
            }
            out += "\n        </div>\n      ";
            }
            out += "\n    </div>\n  ";
            }
            out += "\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n</body>\n</html>\n";
            out
        }
        "games-play" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n\n";
            out += "\n\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  html, body { height: 100%; margin: 0; }\n  .play-bar { display: flex; align-items: center; gap: 12px; padding: 10px 14px;\n    background: var(--bg-card); border-bottom: 1px solid var(--border-glass); }\n  .play-back { color: var(--text-main); text-decoration: none; font-size: 18px; }\n  .play-name { font-size: 14px; font-weight: 700; color: var(--text-main);\n    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .play-mode { margin-left: auto; font-size: 11px; color: var(--text-muted);\n    border: 1px solid var(--border-glass); border-radius: 999px; padding: 3px 9px; }\n  .play-frame-wrap { position: absolute; top: 45px; bottom: 0; left: 0; right: 0; }\n  .play-frame { width: 100%; height: 100%; border: 0; display: block; }\n</style>\n\n<div class=\"play-bar\">\n  <a class=\"play-back\" href=\"";
            out += &(esc(&json!(match get(&l,"backHref").as_str() { Some(s) if !s.is_empty() => s.to_string(), _ => "/games".into() })));
            out += "\" aria-label=\"Back\">&#8592;</a>\n  <div class=\"play-name\">";
            out += &(esc(get(get(&l,"game"),"name")));
            out += "</div>\n  <div class=\"play-mode\">";
            out += &(esc(&json!(if get(&l,"mode").as_str() == Some("demo") { "DEMO".into() } else { t("balance") })));
            out += "</div>\n</div>\n\n<div class=\"play-frame-wrap\">\n  ";
            out += "\n  <iframe class=\"play-frame\" src=\"";
            out += &(esc(get(&l,"launchUrl")));
            out += "\"\n          allow=\"autoplay; fullscreen; clipboard-write\"\n          sandbox=\"allow-scripts allow-same-origin allow-forms allow-popups\"\n          referrerpolicy=\"no-referrer\"\n          title=\"";
            out += &(esc(get(get(&l,"game"),"name")));
            out += "\"></iframe>\n</div>\n\n</body>\n</html>\n";
            out
        }
        "reset-support" => {
            let sup = if truthy(get(&l, "support")) { get(&l, "support").clone() } else { json!({}) };
            let who = slice_utf16(&or(get(&l, "identifier"), ""), 60);
            let wa_text = js_replace(&t("reset_support_wa_text"), "{user}", if who.is_empty() { "-" } else { &who });
            let wa = if truthy(get(&sup, "whatsapp")) { format!("https://wa.me/{}?text={}", text(get(&sup, "whatsapp")), encode_uri(&wa_text)) } else { String::new() };
            let tel = if truthy(get(&sup, "phone")) { format!("tel:+{}", text(get(&sup, "phone"))) } else { String::new() };
            let any = truthy(get(&sup, "telegramUrl")) || !wa.is_empty() || truthy(get(&sup, "messengerUrl")) || !tel.is_empty();
            let mut out = String::new();
            out += "\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .rs-box { margin: 14px 0 4px; padding: 12px 14px; border-radius: 14px; border: 1px solid var(--border-glass); background: var(--bg-card, rgba(255,255,255,.04)); }\n  .rs-note { font-size: .84rem; line-height: 1.6; color: var(--text-muted); margin: 0; }\n  .rs-row { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; margin-top: 10px; }\n  .rs-btn { display: inline-flex; align-items: center; justify-content: center; gap: 8px; min-height: 44px; padding: 10px 12px;\n            border-radius: 12px; font-weight: 800; font-size: .86rem; text-decoration: none; color: #fff !important; -webkit-text-fill-color: #fff !important; }\n  .rs-btn i { font-size: 1.1rem; color: #fff !important; -webkit-text-fill-color: #fff !important; }\n  .rs-tg { background: linear-gradient(135deg, #2AABEE, #1E88D0); box-shadow: 0 8px 18px -8px rgba(42,171,238,.7); }\n  .rs-wa { background: linear-gradient(135deg, #25D366, #128C4A); box-shadow: 0 8px 18px -8px rgba(37,211,102,.7); }\n  .rs-ms { background: linear-gradient(135deg, #A033FF, #0084FF); box-shadow: 0 8px 18px -8px rgba(0,132,255,.7); }\n  .rs-call { background: linear-gradient(135deg, #F59E0B, #D97706); box-shadow: 0 8px 18px -8px rgba(245,158,11,.7); }\n  .rs-form { margin-top: 12px; padding-top: 12px; border-top: 1px dashed var(--border-glass); }\n  .rs-form-title { font-weight: 800; font-size: .92rem; margin: 0 0 4px; color: var(--text-main); }\n  .rs-form textarea { width: 100%; min-height: 76px; resize: vertical; font: inherit; }\n  .rs-hp { position: absolute !important; left: -9999px !important; width: 1px; height: 1px; overflow: hidden; }\n  .rs-send { width: 100%; justify-content: center; padding: 11px; margin-top: 8px; }\n</style>\n<div class=\"rs-box\">\n  <p class=\"rs-note\">";
            out += &(te(if any { "reset_support_note" } else { "reset_support_note_plain" }));
            out += "</p>\n  ";
            if any {
            out += "\n    <div class=\"rs-row\">\n      ";
            if !wa.is_empty() {
            out += "\n        <a class=\"rs-btn rs-wa\" href=\"";
            out += &(esc(&json!(wa)));
            out += "\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-whatsapp\"></i>";
            out += &(te("reset_support_whatsapp"));
            out += "</a>\n      ";
            }
            out += "\n      ";
            if truthy(get(&sup,"telegramUrl")) {
            out += "\n        <a class=\"rs-btn rs-tg\" href=\"";
            out += &(esc(get(&sup,"telegramUrl")));
            out += "\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-telegram\"></i>";
            out += &(te("reset_support_telegram"));
            out += "</a>\n      ";
            }
            out += "\n      ";
            if truthy(get(&sup,"messengerUrl")) {
            out += "\n        <a class=\"rs-btn rs-ms\" href=\"";
            out += &(esc(get(&sup,"messengerUrl")));
            out += "\" target=\"_blank\" rel=\"noopener noreferrer\"><i class=\"fab fa-facebook-messenger\"></i>";
            out += &(te("reset_support_messenger"));
            out += "</a>\n      ";
            }
            out += "\n      ";
            if !tel.is_empty() {
            out += "\n        <a class=\"rs-btn rs-call\" href=\"";
            out += &(esc(&json!(tel)));
            out += "\"><i class=\"fas fa-phone\"></i>";
            out += &(te("reset_support_call"));
            out += "</a>\n      ";
            }
            out += "\n    </div>\n  ";
            }
            out += "\n\n  <form class=\"rs-form\" action=\"/forgot-password/message\" method=\"POST\" autocomplete=\"off\">\n    <p class=\"rs-form-title\">";
            out += &(te("reset_msg_title"));
            out += "</p>\n    <p class=\"rs-note\">";
            out += &(te("reset_msg_hint"));
            out += "</p>\n    <div class=\"rs-hp\" aria-hidden=\"true\"><input type=\"text\" name=\"website\" tabindex=\"-1\" autocomplete=\"off\"></div>\n    <div class=\"form-group\">\n      <label class=\"form-label\" for=\"rs-identifier\">";
            out += &(te("reset_identifier_label"));
            out += "</label>\n      <input type=\"text\" id=\"rs-identifier\" name=\"identifier\" class=\"form-input\" value=\"";
            out += &(esc(&json!(or(get(&l,"identifier"), ""))));
            out += "\"\n             placeholder=\"";
            out += &(te("reset_identifier_placeholder"));
            out += "\" autocomplete=\"username\" autocapitalize=\"none\" spellcheck=\"false\" maxlength=\"254\" required>\n    </div>\n    <textarea name=\"message\" class=\"form-input\" maxlength=\"300\" required placeholder=\"";
            out += &(te("reset_msg_placeholder"));
            out += "\"></textarea>\n    <button type=\"submit\" class=\"btn btn-primary rs-send\"><i class=\"fas fa-paper-plane\"></i> ";
            out += &(te("reset_msg_send"));
            out += "</button>\n  </form>\n</div>\n";
            out
        }
        "reset-password-code" => {
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .rpc-1 { min-height: 100vh; display: flex; align-items: center; justify-content: center; background: var(--bg-dark); }\n  .rpc-2 { width: 100%; max-width: 400px; padding: 1rem; }\n  .rpc-3 { justify-content: center; font-size: 1.2rem; }\n  .rpc-4 { color: var(--text-muted); font-size: .88rem; line-height: 1.6; margin-bottom: 1rem; }\n  .rpc-5 { width: 100%; justify-content: center; padding: 12px; }\n  .rpc-6 { text-align: center; margin-top: 1rem; color: var(--text-muted); font-size: .9rem; }\n  .rpc-7 { color: var(--secondary); }\n  .rpc-code { font-family: ui-monospace, SFMono-Regular, Menlo, monospace; letter-spacing: .28em; text-transform: uppercase; text-align: center; font-size: 1.15rem; font-weight: 700; }\n</style>\n\n<div class=\"rpc-1\">\n  <div class=\"rpc-2\">\n    <div class=\"card glass\">\n      <div class=\"card-header rpc-3\">";
            out += &(te("reset_code_title"));
            out += "</div>\n      <div class=\"card-body\">\n        ";
            out += &render(root, "flash", locals_json, lang, stamp);
            out += "\n        <p class=\"rpc-4\">";
            out += &(esc(&json!(js_replace(&t("reset_code_intro"), "{n}", &string_of(l.get("ttlMinutes"))))));
            out += "</p>\n        ";
            out += &render(root, "reset-support", locals_json, lang, stamp);
            out += "\n        <form action=\"/reset-password/code\" method=\"POST\" autocomplete=\"off\">\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"identifier\">";
            out += &(te("reset_identifier_label"));
            out += "</label>\n            <input type=\"text\" id=\"identifier\" name=\"identifier\" class=\"form-input\" value=\"";
            out += &(esc(get(&l,"identifier")));
            out += "\"\n                   placeholder=\"";
            out += &(te("reset_identifier_placeholder"));
            out += "\" autocomplete=\"username\" autocapitalize=\"none\"\n                   spellcheck=\"false\" maxlength=\"254\" required>\n          </div>\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"code\">";
            out += &(te("reset_code_label"));
            out += "</label>\n            <input type=\"text\" id=\"code\" name=\"code\" class=\"form-input rpc-code\" placeholder=\"";
            out += &(te("reset_code_placeholder"));
            out += "\"\n                   autocomplete=\"one-time-code\" autocapitalize=\"characters\" spellcheck=\"false\" maxlength=\"12\" required>\n          </div>\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"password\">";
            out += &(te("new_password"));
            out += "</label>\n            <input type=\"password\" id=\"password\" name=\"password\" class=\"form-input\" placeholder=\"";
            out += &(te("min_6_chars"));
            out += "\"\n                   autocomplete=\"new-password\" required minlength=\"8\">\n          </div>\n          <div class=\"form-group\">\n            <label class=\"form-label\" for=\"confirmPassword\">";
            out += &(te("confirm_password_label"));
            out += "</label>\n            <input type=\"password\" id=\"confirmPassword\" name=\"confirmPassword\" class=\"form-input\" placeholder=\"••••••••\"\n                   autocomplete=\"new-password\" required minlength=\"8\">\n          </div>\n          <button type=\"submit\" class=\"btn btn-primary rpc-5\">";
            out += &(te("save_password"));
            out += "</button>\n        </form>\n        <p class=\"rpc-6\"><a class=\"rpc-7\" href=\"/forgot-password\">";
            out += &(te("reset_need_code_link"));
            out += "</a></p>\n        <p class=\"rpc-6\"><a class=\"rpc-7\" href=\"/login\">";
            out += &(te("back_to_login"));
            out += "</a></p>\n      </div>\n    </div>\n  </div>\n</div>\n";
            out
        }
        "lobby-banner" => {
            let kind = or(get(&l, "kind"), "");
            let g = get(&l, "g");
            let suspended = truthy(get(g, "suspended"));
            let lb_tag = if suspended { "div" } else { "a" };
            let (hero, tiles): (&[&str], &[&str]) = match kind.as_str() {
                "sports" => (&["football", "trophy", "cricket"], &["cricket", "football", "basketball", "tennis", "volleyball", "badminton"]),
                "esports" => (&["es-headset", "es-pad", "es-moba"], &["es-moba", "shooter", "es-strategy", "royale", "es-efootball", "es-ebasket"]),
                _ => (&[], &[]),
            };
            let mut out = String::new();
            out += "\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .lb { --a: #00d49a; --b: #2fb2f0; --c: #7df5dc; position: relative; display: block; overflow: hidden; border-radius: 22px; text-decoration: none; color: #fff; isolation: isolate;\n    background: radial-gradient(75% 60% at 50% 30%, color-mix(in srgb, var(--a) 40%, transparent), transparent 72%), radial-gradient(60% 55% at 100% 0, color-mix(in srgb, var(--b) 42%, transparent), transparent 74%), linear-gradient(180deg, #071a1a, #060d10 62%, #04080b);\n    border: 1px solid color-mix(in srgb, var(--a) 60%, transparent); box-shadow: 0 14px 34px rgba(0,0,0,.5), 0 0 26px color-mix(in srgb, var(--a) 20%, transparent); }\n  .lb--esports { --a: #2fb2f0; --b: #00d49a; --c: #8fe0ff; }\n  .lb::before { content: ''; position: absolute; left: 50%; top: 24%; width: 170%; aspect-ratio: 1; transform: translate(-50%, -50%); z-index: -1; opacity: .09;\n    background: repeating-conic-gradient(#fff 0 5deg, transparent 5deg 15deg); -webkit-mask: radial-gradient(closest-side, #000, transparent 72%); mask: radial-gradient(closest-side, #000, transparent 72%); }\n  .lb-head { display: block; text-align: center; padding: 12px 14px 0; }\n  #casinoHome .lb .lb-title { display: block; padding-top: .22em; margin-top: -.12em; font-size: clamp(28px, 9vw, 60px); font-weight: 900; line-height: 1.2; letter-spacing: .01em; background: linear-gradient(180deg, #fff 30%, var(--c)); -webkit-background-clip: text; background-clip: text; color: transparent !important; -webkit-text-fill-color: transparent !important; filter: drop-shadow(0 3px 0 rgba(0,0,0,.45)); }\n  .lb-sub { display: block; margin-top: 0; font-size: clamp(12px, 3.4vw, 16px); font-weight: 600; color: #e9f3ff; }\n  .lb-hero { display: block; position: relative; height: clamp(112px, 32vw, 230px); margin-top: 2px; }\n  .lb-hero img { position: absolute; bottom: 0; width: auto; height: 72%; object-fit: contain; filter: drop-shadow(0 14px 14px rgba(0,0,0,.5)); }\n  .lb-hero img:nth-child(1) { right: 56%; margin-right: 8%; }\n  .lb-hero img:nth-child(3) { left: 56%; margin-left: 8%; }\n  .lb-hero img:nth-child(2) { left: 0; right: 0; margin: 0 auto; height: 96%; z-index: 1; }\n  .lb--esports .lb-hero img:nth-child(2) { height: 74%; bottom: 8%; }\n  .lb--esports .lb-hero img:nth-child(1) { margin-right: 13%; }\n  .lb--esports .lb-hero img:nth-child(3) { margin-left: 13%; }\n  .lb-cta { position: relative; z-index: 2; display: flex; width: fit-content; align-items: center; gap: 9px; margin: 8px auto 0; padding: 9px 28px; border-radius: 999px; font-size: 16px; font-weight: 800; color: #03181a !important; background: linear-gradient(100deg, #00d49a, #2fb2f0); box-shadow: 0 4px 0 #075a63, 0 10px 20px rgba(0,0,0,.4); }\n  #casinoHome .lb .lb-cta, #casinoHome .lb .lb-cta > * { color: #03181a !important; -webkit-text-fill-color: #03181a !important; }\n  .lb-tiles { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 26px 9px; padding: 38px 11px 12px; }\n  .lb-tile { position: relative; display: flex; align-items: flex-end; justify-content: center; height: clamp(60px, 16.5vw, 112px); padding: 0 4px 6px; border-radius: 14px; background: linear-gradient(180deg, color-mix(in srgb, var(--a) 26%, #0b1518), #0a1216); border: 1px solid color-mix(in srgb, var(--a) 42%, transparent); box-shadow: inset 0 1px 0 rgba(255,255,255,.3), 0 8px 18px rgba(0,0,0,.35); }\n  .lb-tile img { position: absolute; left: 50%; bottom: 27px; width: 84%; height: clamp(58px, 16.5vw, 112px); object-fit: contain; transform: translateX(-50%); filter: drop-shadow(0 9px 8px rgba(0,0,0,.5)); }\n  .lb-tile span { position: relative; font-size: clamp(11.5px, 3.3vw, 16px); font-weight: 800; line-height: 1.25; text-align: center; white-space: nowrap; text-shadow: 0 1px 3px #000; }\n  .lb.is-off { filter: grayscale(.7); opacity: .6; cursor: not-allowed; }\n  .lb:focus-visible { outline: 3px solid var(--c); outline-offset: 3px; }\n  @media (min-width: 768px) { .lb { max-width: 760px; margin: 0 auto; } }\n  @media (prefers-reduced-motion: no-preference) {\n    .lb-hero img, .lb-tile img { animation: lb-pop .6s cubic-bezier(.2, 1.5, .4, 1) backwards; }\n    .lb-hero img:nth-child(1) { animation-delay: .12s; } .lb-hero img:nth-child(3) { animation-delay: .2s; }\n    .lb-tile:nth-child(1) img { animation-delay: .24s; } .lb-tile:nth-child(2) img { animation-delay: .31s; } .lb-tile:nth-child(3) img { animation-delay: .38s; }\n    .lb-tile:nth-child(4) img { animation-delay: .45s; } .lb-tile:nth-child(5) img { animation-delay: .52s; } .lb-tile:nth-child(6) img { animation-delay: .59s; }\n    .lb:active .lb-cta { transform: translateY(4px); }\n    @keyframes lb-pop { from { opacity: 0; scale: .3; translate: 0 40px; } }\n  }\n</style>\n<";
            out += &(esc(&json!(lb_tag)));
            out += " class=\"lb lb--";
            out += &(esc(get(&l,"kind")));
            out += &(esc(&json!(if suspended { " is-off" } else { "" })));
            out += "\"";
            if suspended {
            out += " aria-disabled=\"true\"";
            } else {
            out += " href=\"/games/launch/";
            out += &(esc(&json!(encode_uri(&text(get(g,"provider"))))));
            out += "/";
            out += &(esc(&json!(encode_uri(&text(get(g,"provider_game_id"))))));
            out += "\" aria-label=\"";
            out += &(esc(get(g,"name")));
            out += "\"";
            }
            out += ">\n  <span class=\"lb-head\"><span class=\"lb-title\">";
            out += &(te(&format!("lb_{kind}_title")));
            out += "</span><span class=\"lb-sub\">";
            out += &(te(&format!("lb_{kind}_sub")));
            out += "</span></span>\n  <span class=\"lb-hero\" aria-hidden=\"true\">";
            for n in hero {
            out += "<img src=\"/images/lobby/";
            out += &(esc(&json!(*n)));
            out += ".webp\" alt=\"\" decoding=\"async\">";
            }
            out += "</span>\n  <span class=\"lb-cta\">";
            if suspended {
            out += &(te("auto_suspend_badge"));
            } else {
            out += "<i class=\"fas fa-play\" aria-hidden=\"true\"></i><b>";
            out += &(te("lb_enter"));
            out += "</b>";
            }
            out += "</span>\n  <span class=\"lb-tiles\">";
            for n in tiles {
            out += "<span class=\"lb-tile\"><img src=\"/images/lobby/";
            out += &(esc(&json!(*n)));
            out += ".webp\" alt=\"\" decoding=\"async\"><span>";
            out += &(te(&format!("lb_{}", n.replacen("es-", "", 1))));
            out += "</span></span>";
            }
            out += "</span>\n</";
            out += &(esc(&json!(lb_tag)));
            out += ">\n";
            out
        }
        "home-popups" => {
            let hp_en = get(&l, "lang").as_str() == Some("en");
            let hp_msg = get(&l, "activeAnnouncements").as_array().and_then(|a| a.iter().find(|x| get(x, "type").as_str() == Some("inapp"))).cloned();
            let hp_app = if !truthy(get(&l, "isAgentUser")) && truthy(get(&l, "appPopup")) { Some(get(&l, "appPopup").clone()) } else { None };
            let hp_line: Vec<String> = t("hp_app_line").split("{site}").map(str::to_string).collect();
            let hp_amt = match &hp_app { Some(a) => locale_num(a.get("bonus"), hp_en), None => String::new() };
            let hp_title = match &hp_msg {
                Some(m) if hp_en && truthy(get(m, "title_en")) => text(get(m, "title_en")),
                Some(m) if truthy(get(m, "title_bn")) => text(get(m, "title_bn")),
                _ => t("hp_new_message"),
            };
            let hp_text = match &hp_msg {
                Some(m) if hp_en && truthy(get(m, "message_en")) => text(get(m, "message_en")),
                Some(m) => text(get(m, "message_bn")),
                None => String::new(),
            };
            let mut out = String::new();
            out += "\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .hp { position: fixed; z-index: 10020; color: #14201c; background: rgba(255,255,255,.84); -webkit-backdrop-filter: blur(14px) saturate(1.5); backdrop-filter: blur(14px) saturate(1.5); border: 1px solid rgba(255,255,255,.65); box-shadow: 0 12px 34px rgba(0,0,0,.4); transition: transform .4s cubic-bezier(.2,.9,.3,1.1), opacity .3s; opacity: 0; visibility: hidden; }\n  .hp.is-on { opacity: 1; visibility: visible; transform: none !important; }\n  .hp-top { top: calc(10px + env(safe-area-inset-top, 0px)); left: 12px; right: 12px; max-width: 520px; margin: 0 auto; display: flex; align-items: center; gap: 12px; padding: 14px 12px 14px 20px; border-radius: 14px; transform: translateY(-130%); }\n  .hp-top::before { content: ''; position: absolute; left: 7px; top: 9px; bottom: 9px; width: 4px; border-radius: 4px; background: #1286f3; }\n  .hp-ic { flex: 0 0 30px; height: 30px; border-radius: 50%; display: grid; place-items: center; background: #1286f3; font-size: 14px; }\n  .hp-tx { flex: 1; min-width: 0; font-size: 14px; line-height: 1.45; overflow-wrap: anywhere; }\n  .hp-tx b { display: block; font-size: 15px; }\n  @font-face { font-family: 'Baloo Da 2'; font-weight: 700; font-display: swap; src: url(/fonts/site/baloo-da-2-bengali-700-normal.woff2) format('woff2'); unicode-range: U+0951-0952, U+0964-0965, U+0980-09FE, U+200C-200D, U+20B9; }\n  @font-face { font-family: 'Baloo Da 2'; font-weight: 700; font-display: swap; src: url(/fonts/site/baloo-da-2-latin-700-normal.woff2) format('woff2'); unicode-range: U+0000-00FF; }\n  .hp-app { left: 0; right: 0; bottom: 0; max-width: 560px; margin: 0 auto; border: 0; border-top: 2px solid #00d49a; border-radius: 28px 28px 0 0; padding: 22px 18px calc(18px + env(safe-area-inset-bottom, 0px)); transform: translateY(110%); text-align: center; font-family: 'Baloo Da 2', 'Hind Siliguri', sans-serif; font-weight: 700;\n    background: radial-gradient(90% 60% at 50% 0, rgba(0,212,154,.34), transparent 75%), linear-gradient(180deg, rgba(10,27,28,.74), rgba(5,9,12,.86)); -webkit-backdrop-filter: blur(22px) saturate(1.6); backdrop-filter: blur(22px) saturate(1.6); box-shadow: 0 -10px 44px rgba(0,212,154,.28), inset 0 1px 0 rgba(255,255,255,.22); }\n  .hp-app > img { display: block; width: min(250px, 66%); height: auto; margin: 0 auto; filter: drop-shadow(0 3px 8px rgba(0,0,0,.45)); }\n  .hp-app p { margin: 12px auto 0; max-width: 300px; font-size: 22px; line-height: 1.4; }\n  .hp-app .hp-amt { display: inline-block; margin-top: 10px; padding: 8px 26px 3px; border: 2px solid #9df7e2; border-radius: 16px; font-size: 38px; line-height: 1.2; background: linear-gradient(100deg, rgba(0,168,124,.92), rgba(31,143,208,.92)); box-shadow: 0 0 26px rgba(0,212,154,.55); }\n  .hp-app .hp-win { margin-top: 8px; }\n  .hp.hp-app p, .hp.hp-app .hp-amt { color: #fff !important; -webkit-text-fill-color: #fff !important; }\n  .hp.hp-app p em { font-style: normal; color: #ffd235 !important; -webkit-text-fill-color: #ffd235 !important; }\n  .hp.hp-app .hp-x { position: absolute; top: 14px; right: 14px; background: rgba(255,255,255,.18) !important; }\n  .hp .hp-tx, .hp .hp-tx * { color: #14201c !important; -webkit-text-fill-color: #14201c !important; }\n  .hp .hp-ic, .hp .hp-ic i { color: #fff !important; }\n  .hp button.hp-x { flex: 0 0 34px; width: 34px; height: 34px; min-width: 0 !important; min-height: 0 !important; padding: 0 !important; border: 0; border-radius: 50%; display: grid; place-items: center; font-size: 16px; cursor: pointer; color: #fff !important; background: rgba(20,32,28,.55) !important; box-shadow: none; }\n  .hp-acts { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; margin-top: 18px; }\n  .hp a.hp-go { display: flex; align-items: center; justify-content: center; gap: 10px; min-height: 56px; border: 1.5px solid transparent; border-radius: 15px; font-size: 19px; text-decoration: none; color: #03181a !important; -webkit-text-fill-color: #03181a !important; background: linear-gradient(100deg, #00d49a, #2fb2f0) border-box; box-shadow: 0 6px 18px rgba(0,212,154,.3); }\n  .hp a.hp-go.is-line { border-color: #2fb2f0; color: #fff !important; -webkit-text-fill-color: #fff !important; background: rgba(13,26,30,.66); box-shadow: none; }\n  .hp a.hp-go b, .hp a.hp-go i { color: inherit !important; -webkit-text-fill-color: inherit !important; }\n  .hp a.hp-go i { font-size: 27px; }\n  .hp button.hp-skip { grid-column: 1 / -1; justify-self: center; min-height: 40px !important; padding: 4px 12px; border: 0; font: inherit; font-size: 16px; text-decoration: underline; text-underline-offset: 4px; cursor: pointer; color: #7fe9d2 !important; -webkit-text-fill-color: #7fe9d2 !important; background: none !important; box-shadow: none; }\n  .hp-dim { position: fixed; inset: 0; z-index: 10019; background: rgba(0,0,0,.34); -webkit-backdrop-filter: blur(6px); backdrop-filter: blur(6px); opacity: 0; visibility: hidden; transition: opacity .3s, visibility .3s; }\n  .hp-dim.is-on { opacity: 1; visibility: visible; }\n  @media (prefers-reduced-motion: reduce) { .hp, .hp-dim { transition: none; } }\n</style>\n<div class=\"hp hp-top\" id=\"msgPop\" role=\"status\" aria-live=\"polite\"";
            out += &(if hp_msg.is_some() { " data-ready" } else { "" });
            out += ">\n  <span class=\"hp-ic\" aria-hidden=\"true\"><i class=\"fas fa-info\"></i></span>\n  <div class=\"hp-tx\"><b id=\"msgPopTitle\">";
            out += &(esc(&json!(hp_title)));
            out += "</b><span id=\"msgPopText\">";
            out += &(esc(&json!(hp_text)));
            out += "</span></div>\n  <button type=\"button\" class=\"hp-x\" data-hp-close aria-label=\"";
            out += &(te("ann_close"));
            out += "\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n</div>\n";
            if hp_app.as_ref().is_some_and(|a| truthy(get(a, "show"))) {
            out += "\n<div class=\"hp-dim\" id=\"appPopDim\"></div>\n<div class=\"hp hp-app\" id=\"appPop\" role=\"dialog\" aria-label=\"";
            out += &(te("hp_app_btn"));
            out += "\">\n  <button type=\"button\" class=\"hp-x\" data-hp-close aria-label=\"";
            out += &(te("ann_close"));
            out += "\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n  <img src=\"/images/brand/bet420-logo-clear.webp\" alt=\"bet420.net\" width=\"640\" height=\"206\">\n  <p>";
            out += &(esc(&json!(hp_line.first().cloned().unwrap_or_default())));
            out += "<em>bet420.net</em>";
            out += &(esc(&json!(hp_line.get(1).cloned().unwrap_or_default())));
            out += "</p>\n  <span class=\"hp-amt\">🎁 ";
            out += &(esc(&json!(js_replace(&t("hp_app_amount"), "{amount}", &hp_amt))));
            out += "</span>\n  <p class=\"hp-win\">";
            out += &(te("hp_app_win"));
            out += "</p>\n  <div class=\"hp-acts\">\n    <a class=\"hp-go\" href=\"/app/bet420.apk\"><i class=\"fab fa-android\" aria-hidden=\"true\"></i><b>Android</b></a>\n    <a class=\"hp-go is-line\" href=\"/app/update#iphone\"><i class=\"fab fa-apple\" aria-hidden=\"true\"></i><b>iPhone</b></a>\n    <button type=\"button\" class=\"hp-skip\" data-hp-close>";
            out += &(te("hp_app_skip"));
            out += "</button>\n  </div>\n</div>\n";
            }
            out += "\n<script type=\"application/json\" id=\"homePopupsConfig\">";
            out += &(json_safe(json!({"claim": hp_app.as_ref().is_some_and(|a| truthy(get(a, "claim"))), "inApp": truthy(get(&l, "inApp")), "bonusDone": js_replace(&t("hp_bonus_done"), "{amount}", &hp_amt)})));
            out += "</script>\n<script src=\"/js/views/home-popups.js?v=";
            out += &(esc(&json!(or(get(&l,"assetVersion"), "dev"))));
            out += "\" defer></script>\n";
            out
        }
        "profile-transactions" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let txs = get(&l, "transactions").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n<div class=\"container ix60-1\">\n  <div class=\"im61-1\">\n    <a class=\"ix60-2\" href=\"/profile\" data-back>←</a>\n    <h1 class=\"ix60-3\">💳 ";
            out += &(te("txn_title"));
            out += "</h1>\n  </div>\n\n  ";
            if !txs.is_empty() {
            out += "\n    <div class=\"im61-2\">\n      ";
            for tx in &txs {
            out += "\n        <div class=\"card glass ix60-4\">\n          <div class=\"im61-3\">\n            <div class=\"ix60-5\">\n                ";
            out += &(esc(&json!(match get(tx,"type").as_str() { Some("deposit") => "💰", Some("withdraw") => "💸", Some("lucky_wheel") => "🎡", Some("bet") => "🎲", _ => "✨" })));
            out += "\n            </div>\n            <div>\n              <div class=\"dz60-1\">";
            out += &(esc(&json!(or(get(tx,"description"), &text(get(tx,"type"))))));
            out += "</div>\n              <div class=\"dz60-2\">";
            out += &(esc(&json!(locale_day(tx.get("created_at"), en))));
            out += "</div>\n            </div>\n          </div>\n          <div style=\"color:";
            out += &(esc(&json!(if js_num(tx.get("amount")) > 0.0 { "#10b981" } else { "#ef4444" })));
            out += "; font-weight:bold; font-size:16px; font-family: 'Teko', sans-serif;\">\n            ";
            out += &(esc(&json!(if js_num(tx.get("amount")) > 0.0 { "+" } else { "" })));
            out += &(esc(&json!(as_shown(tx.get("amount"), true))));
            out += "\n          </div>\n        </div>\n      ";
            }
            out += "\n    </div>\n  ";
            } else if truthy(get(&l,"loadError")) {
            out += "\n    ";
            out += "\n    <style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Every migrated declaration was proved cascade-equivalent:\n     see tools/cascade-check.js. */\n  .dz60-1 { color: var(--text-main); font-size: 14px; }\n  .dz60-2 { color: var(--text-muted); font-size: 12px; }\n  .dz60-3 { text-align: center; padding: 40px; color: var(--text-muted); }\n  .dz60-4 { font-size: 48px; margin-bottom: 12px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). A declaration was moved only when no !important rule in\n     the site CSS can match this element for that property. */\n  .ix60-1 { padding: 16px; padding-bottom: 100px; }\n  .ix60-2 { color: var(--text-main); text-decoration: none; font-size: 20px; }\n  .ix60-3 { color: var(--text-main); font-size: 18px; font-weight: bold; }\n  .ix60-4 { border-radius: 15px; padding: 16px; display: flex; align-items: center; justify-content: space-between; border: 1px solid var(--border-glass); }\n  .ix60-5 { width: 45px; height: 45px; border-radius: 12px; background: rgba(255,255,255,0.05); display: flex; align-items: center; justify-content: center; font-size: 20px; }\n  /* Inline style attributes migrated to classes (CSP style-src-attr\n     hardening). Only declarations whose properties are free of any\n     !important rule in the site CSS were moved; otherwise such a rule\n     would suddenly start winning and change the layout. */\n  .im61-1 { display: flex; align-items: center; gap: 12px; margin-bottom: 16px; }\n  .im61-2 { display: flex; flex-direction: column; gap: 10px; }\n  .im61-3 { display: flex; align-items: center; gap: 15px; }\n      .tx-load-error { text-align:center; padding:40px; color:#f87171; }\n      .tx-load-error-icon { font-size:48px; margin-bottom:12px; }\n    </style>\n    <div id=\"txLoadError\" role=\"alert\" class=\"tx-load-error\">\n      <div class=\"tx-load-error-icon\">⚠️</div>\n      <div>";
            out += &(te("common_history_load_failed"));
            out += "</div>\n    </div>\n  ";
            } else {
            out += "\n    <div class=\"dz60-3\">\n      <div class=\"dz60-4\">📭</div>\n      <div>";
            out += &(te("txn_none"));
            out += "</div>\n    </div>\n  ";
            }
            out += "\n</div>\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n</body></html>\n";
            out
        }
        "tickets-checkout" => {
            let order = get(&l, "order");
            let balance = js_num(l.get("balance"));
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .ck-wrap { padding: 14px 12px 90px; max-width: 520px; margin: 0 auto; }\n  .ck-title { font-size: 1.3rem; font-weight: 800; margin-bottom: 14px; }\n  .ck-box { background: var(--bg-card); border: 1px solid var(--border-glass);\n    border-radius: 14px; padding: 14px 16px; }\n  .ck-row { display: flex; justify-content: space-between; padding: 7px 0; font-size: 13px; }\n  .ck-row span:first-child { color: var(--text-muted); }\n  .ck-total { border-top: 1px solid var(--border-glass); margin-top: 8px; padding-top: 10px;\n    font-weight: 700; font-size: 15px; }\n  .ck-btn { width: 100%; margin-top: 14px; padding: 12px; border-radius: 12px; border: 0;\n    background: var(--gold); color: #000; font-weight: 700; cursor: pointer; }\n  .ck-btn[disabled] { background: rgba(255,255,255,.08); color: var(--text-muted); cursor: not-allowed; }\n  .ck-msg { margin-top: 12px; font-size: 13px; color: #ff6b6b; }\n  .ck-hint { font-size: 11px; color: var(--text-muted); margin-top: 10px; }\n  /* বোতামের চেহারায় একটা লিংক — ইনলাইন style অ্যাট্রিবিউট এড়াতে ক্লাস\n     (docs/CSP.md, style-src-attr হার্ডেনিং)। */\n  .ck-btn-link { display: block; text-align: center; text-decoration: none; line-height: 1.4; }\n</style>\n\n<div class=\"ck-wrap\">\n  <div class=\"ck-title\">";
            out += &(esc(&json!(t("tickets_checkout"))));
            out += "</div>\n\n  <div class=\"ck-box\">\n    <div class=\"ck-row\"><span>";
            out += &(esc(&json!(t("tickets_event"))));
            out += "</span><span>";
            out += &(esc(get(order,"title")));
            out += "</span></div>\n    <div class=\"ck-row\"><span>";
            out += &(esc(&json!(t("tickets_category"))));
            out += "</span><span>";
            out += &(esc(get(order,"category_name")));
            out += "</span></div>\n    <div class=\"ck-row\"><span>";
            out += &(esc(&json!(t("tickets_quantity"))));
            out += "</span><span>";
            out += &(esc(get(order,"qty")));
            out += "</span></div>\n    <div class=\"ck-row\"><span>";
            out += &(esc(&json!(t("tickets_unit_price"))));
            out += "</span><span>৳ ";
            out += &(esc(&json!(locale_num(order.get("unit_price"), true))));
            out += "</span></div>\n    <div class=\"ck-row ck-total\"><span>";
            out += &(esc(&json!(t("total"))));
            out += "</span><span>৳ ";
            out += &(esc(&json!(locale_num(order.get("total"), true))));
            out += "</span></div>\n\n    <div class=\"ck-row\"><span>";
            out += &(te("balance"));
            out += "</span><span>৳ ";
            out += &(esc(&json!(locale_num(l.get("balance"), true))));
            out += "</span></div>\n\n    ";
            if get(order,"status").as_str() == Some("paid") {
            out += "\n      <div class=\"ck-hint\">";
            out += &(esc(&json!(t("tickets_already_paid"))));
            out += "</div>\n      <a class=\"ck-btn ck-btn-link\" href=\"/tickets/my-tickets\">\n        ";
            out += &(esc(&json!(t("tickets_my_tickets"))));
            out += "\n      </a>\n    ";
            } else {
            out += "\n      <button type=\"button\" class=\"ck-btn\" id=\"ckPay\"\n              ";
            out += &(esc(&json!(if balance < js_num(order.get("total")) { "disabled" } else { "" })));
            out += ">\n        ";
            out += &(esc(&json!(if balance < js_num(order.get("total")) { t("balance_insufficient") } else { t("tickets_pay_from_balance") })));
            out += "\n      </button>\n      ";
            if truthy(get(order,"reserved_until")) {
            out += "\n        <div class=\"ck-hint\">\n          ";
            out += &(esc(&json!(t("tickets_hold_until"))));
            out += "\n          ";
            out += &(esc(&json!(gb_time(order.get("reserved_until")))));
            out += "\n        </div>\n      ";
            }
            out += "\n    ";
            }
            out += "\n    <div class=\"ck-msg\" id=\"ckMsg\" hidden></div>\n  </div>\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n\n<script type=\"application/json\" id=\"ticketCheckoutConfig\">";
            out += &(json_safe(json!({"csrfToken": or(get(&l,"csrfToken"), ""), "orderRef": get(order,"order_ref")})));
            out += "</script>\n<script src=\"/js/views/tickets-checkout.js\"></script>\n</body>\n</html>\n";
            out
        }
        "tickets-event" => {
            let event = get(&l, "event");
            let cats = get(&l, "categories").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n\n";
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .tk-wrap { padding: 14px 12px 90px; }\n  .tk-banner { width: 100%; aspect-ratio: 16/7; object-fit: cover; border-radius: 14px; display: block; margin-bottom: 14px; }\n  .tk-title { font-size: 1.35rem; font-weight: 800; }\n  .tk-meta { font-size: 12px; color: var(--text-muted); margin-top: 4px; }\n  .tk-cat { background: var(--bg-card); border: 1px solid var(--border-glass);\n    border-radius: 12px; padding: 12px 14px; margin-top: 12px; }\n  .tk-cat-top { display: flex; justify-content: space-between; align-items: center; }\n  .tk-cat-name { font-weight: 700; font-size: 14px; color: var(--text-main); }\n  .tk-cat-price { font-weight: 700; color: var(--gold); }\n  .tk-cat-left { font-size: 11px; color: var(--text-muted); margin-top: 3px; }\n  .tk-buy { display: flex; gap: 8px; margin-top: 10px; }\n  .tk-qty { width: 72px; padding: 8px 10px; border-radius: 10px;\n    border: 1px solid var(--border-glass); background: var(--bg-main); color: var(--text-main); }\n  .tk-btn { flex: 1; padding: 9px; border-radius: 10px; border: 0;\n    background: var(--gold); color: #000; font-weight: 700; font-size: 13px; cursor: pointer; }\n  .tk-btn[disabled] { background: rgba(255,255,255,.08); color: var(--text-muted); cursor: not-allowed; }\n  .tk-note { font-size: 11px; color: var(--text-muted); margin-top: 14px; }\n  .tk-msg { margin-top: 12px; font-size: 13px; color: #ff6b6b; }\n</style>\n\n<div class=\"tk-wrap\">\n  ";
            if truthy(get(event,"banner_url")) {
            out += "<img class=\"tk-banner\" src=\"";
            out += &(esc(get(event,"banner_url")));
            out += "\" alt=\"\" aria-hidden=\"true\">";
            }
            out += "\n  <div class=\"tk-title\">";
            out += &(esc(get(event,"title")));
            out += "</div>\n  <div class=\"tk-meta\">";
            out += &(esc(&json!(or(get(event,"competition"), ""))));
            out += "</div>\n  <div class=\"tk-meta\">";
            out += &(esc(&json!(["venue","city","country"].iter().map(|k| get(event,k)).filter(|v| truthy(v)).map(|v| text(v)).collect::<Vec<_>>().join(", "))));
            out += "</div>\n  <div class=\"tk-meta\">";
            out += &(esc(&json!(gb_datetime(event.get("event_date")))));
            out += "</div>\n\n  ";
            for c in &cats {
            out += "\n    <div class=\"tk-cat\">\n      <div class=\"tk-cat-top\">\n        <div class=\"tk-cat-name\">";
            out += &(esc(get(c,"name")));
            out += "</div>\n        <div class=\"tk-cat-price\">৳ ";
            out += &(esc(&json!(locale_num(c.get("price"), true))));
            out += "</div>\n      </div>\n      <div class=\"tk-cat-left\">\n        ";
            out += &(esc(&json!(num_str(js_num(c.get("available"))))));
            out += " ";
            out += &(esc(&json!(t("tickets_available"))));
            out += " ·\n        ";
            out += &(esc(&json!(t("tickets_max_per_user"))));
            out += " ";
            out += &(esc(get(c,"max_per_user")));
            out += "\n      </div>\n      <div class=\"tk-buy\">\n        <input class=\"tk-qty\" type=\"number\" min=\"1\" max=\"";
            out += &(esc(get(c,"max_per_user")));
            out += "\" value=\"1\"\n               data-qty-for=\"";
            out += &(esc(get(c,"id")));
            out += "\" ";
            out += &(esc(&json!(if js_num(c.get("available")) < 1.0 { "disabled" } else { "" })));
            out += ">\n        <button type=\"button\" class=\"tk-btn\" data-reserve=\"";
            out += &(esc(get(c,"id")));
            out += "\"\n                ";
            out += &(esc(&json!(if js_num(c.get("available")) < 1.0 { "disabled" } else { "" })));
            out += ">\n          ";
            out += &(esc(&json!(if js_num(c.get("available")) < 1.0 { t("tickets_sold_out") } else { t("tickets_reserve") })));
            out += "\n        </button>\n      </div>\n    </div>\n  ";
            }
            out += "\n\n  <div class=\"tk-note\">\n    ";
            out += &(esc(&json!(t("tickets_reservation_note"))));
            out += " ";
            out += &(esc(get(&l,"reservationMinutes")));
            out += " ";
            out += &(esc(&json!(t("minutes"))));
            out += ".\n  </div>\n  <div class=\"tk-msg\" id=\"tkMsg\" hidden></div>\n</div>\n\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n\n<script type=\"application/json\" id=\"ticketEventConfig\">";
            out += &(json_safe(json!({"csrfToken": or(get(&l,"csrfToken"), ""), "loggedIn": truthy(get(&l,"user"))})));
            out += "</script>\n<script src=\"/js/views/tickets-event.js\"></script>\n</body>\n</html>\n";
            out
        }
        "agent-account" => {
            let en = get(&l, "lang").as_str() == Some("en");
            let me = get(&l, "me");
            let totals = get(&l, "totals");
            let txs = get(&l, "tx").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &render(root, "head", locals_json, lang, stamp);
            out += "\n";
            out += &render(root, "navbar", locals_json, lang, stamp);
            out += "\n<style nonce=\"";
            out += &(esc(get(&l,"cspNonce")));
            out += "\">\n  .agu-wrap { padding: 16px; padding-bottom: 110px; max-width: 640px; margin: 0 auto; }\n  .agu-card { background: var(--bg-card, rgba(255,255,255,0.04)); border: 1px solid var(--border-color, rgba(255,255,255,0.08)); border-radius: 14px; padding: 16px; margin-bottom: 14px; }\n  .agu-name { font-size: 18px; font-weight: 700; color: var(--text-main); }\n  .agu-label { font-size: 12px; color: var(--text-muted); }\n  .agu-bal { font-size: 28px; font-weight: 800; color: var(--text-main); margin-top: 4px; }\n  .agu-row { display: flex; gap: 10px; }\n  .agu-row > .agu-card { flex: 1; }\n  .agu-num { font-size: 16px; font-weight: 700; margin-top: 4px; }\n  .agu-in { color: #10b981; }\n  .agu-out { color: #ef4444; }\n  .agu-links { display: grid; gap: 10px; }\n  .agu-link { display: flex; align-items: center; gap: 10px; padding: 14px 16px; border-radius: 12px; background: var(--bg-card, rgba(255,255,255,0.04)); border: 1px solid var(--border-color, rgba(255,255,255,0.08)); color: var(--text-main); text-decoration: none; font-weight: 600; }\n  .agu-link i { width: 20px; text-align: center; color: var(--primary, #14b8a6); }\n  .agu-h { font-size: 15px; font-weight: 700; color: var(--text-main); margin: 18px 0 10px; }\n  .agu-tx { display: flex; justify-content: space-between; align-items: center; padding: 10px 0; border-bottom: 1px solid var(--border-color, rgba(255,255,255,0.08)); }\n  .agu-tx:last-child { border-bottom: 0; }\n  .agu-empty { text-align: center; color: var(--text-muted); padding: 18px 0; }\n  .agu-logout { width: 100%; margin-top: 16px; padding: 12px; border-radius: 12px; border: 1px solid var(--border-color, rgba(255,255,255,0.12)); background: transparent; color: var(--text-main); font-weight: 600; }\n</style>\n<div class=\"agu-wrap\">\n  <div class=\"agu-card\">\n    <div class=\"agu-name\"><i class=\"fas fa-user-circle\"></i> ";
            out += &(esc(get(me,"username")));
            out += "</div>\n    <div class=\"agu-label\">";
            out += &(te("agent_col_balance"));
            out += "</div>\n    <div class=\"agu-bal\">৳";
            out += &(esc(&json!(money2(get(me,"coins")))));
            out += "</div>\n  </div>\n\n  <div class=\"agu-row\">\n    <div class=\"agu-card\"><div class=\"agu-label\">";
            out += &(te("agent_user_got"));
            out += "</div><div class=\"agu-num agu-in\">+";
            out += &(esc(&json!(money2(get(totals,"given")))));
            out += "</div></div>\n    <div class=\"agu-card\"><div class=\"agu-label\">";
            out += &(te("agent_user_gave_back"));
            out += "</div><div class=\"agu-num agu-out\">−";
            out += &(esc(&json!(money2(get(totals,"taken")))));
            out += "</div></div>\n  </div>\n\n  <div class=\"agu-links\">\n    <a class=\"agu-link\" href=\"/profile/history\"><i class=\"fas fa-clipboard-list\"></i> ";
            out += &(te("pf2_bet_history"));
            out += "</a>\n    <a class=\"agu-link\" href=\"/profile/stats\"><i class=\"fas fa-shuffle\"></i> ";
            out += &(te("pf2_profit_loss"));
            out += "</a>\n  </div>\n\n  <div class=\"agu-h\">";
            out += &(te("agent_user_tx_heading"));
            out += "</div>\n  <div class=\"agu-card\">\n    ";
            if !txs.is_empty() { for x in &txs { let in_flow = get(x,"type").as_str() == Some("agent_credit");
            out += "\n      <div class=\"agu-tx\">\n        <div>\n          <div>";
            out += &(esc(&json!(if in_flow { t("agent_user_got") } else { t("agent_user_gave_back") })));
            out += "</div>\n          <div class=\"agu-label\">";
            out += &(esc(&json!(if en { gb_datetime(x.get("created_at")) } else { locale_date(x.get("created_at"), false) })));
            out += "</div>\n        </div>\n        <div class=\"agu-num ";
            out += &(esc(&json!(if in_flow { "agu-in" } else { "agu-out" })));
            out += "\">";
            out += &(esc(&json!(if in_flow { "+" } else { "−" })));
            out += &(esc(&json!(money2(&json!(js_num(x.get("amount")).abs())))));
            out += "</div>\n      </div>\n    ";
            } } else {
            out += "\n      <div class=\"agu-empty\">";
            out += &(te("agent_ledger_empty"));
            out += "</div>\n    ";
            }
            out += "\n  </div>\n\n  <form method=\"POST\" action=\"/logout\">\n    <button type=\"submit\" class=\"agu-logout\"><i class=\"fas fa-right-from-bracket\"></i> ";
            out += &(te("agent_logout_btn"));
            out += "</button>\n  </form>\n</div>\n";
            out += &render(root, "bottom-nav", locals_json, lang, stamp);
            out += "\n</body></html>\n";
            out
        }
        "admin-tournaments" => {
            let stats = get(&l, "stats");
            let tours = get(&l, "tournaments").as_array().cloned().unwrap_or_default();
            let mut out = String::new();
            out += &admin_layout(root, &l, lang, stamp, json!({"pageId": "tournaments", "part": "open", "title": t("admin_title_tournaments"), "active": "tournaments", "pageHeader": {"phTitle": t("ato_title"), "phSubtitle": t("ato_sub")}}));
            out += "\n  \n    \n    \n      \n      \n\n      <div class=\"u-grid u-grid--kpi dz34-1\">\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_label_total"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm\">";
            out += &(esc(&json!(or(get(stats,"total"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_live"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz34-2\">";
            out += &(esc(&json!(or(get(stats,"live"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_upcoming"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz34-3\">";
            out += &(esc(&json!(or(get(stats,"upcoming"), "0"))));
            out += "</div></div>\n        <div class=\"ui-card ui-kpi\"><div class=\"ui-kpi__label\">";
            out += &(te("admin_status_completed"));
            out += "</div><div class=\"ui-kpi__value ui-kpi__value--sm dz34-4\">";
            out += &(esc(&json!(or(get(stats,"completed"), "0"))));
            out += "</div></div>\n      </div>\n\n      <div class=\"ui-card dz34-5\">\n        <div class=\"dz34-6\"><i class=\"fas fa-trophy dz34-3\"></i> ";
            out += &(te("admin_tournament_create_heading"));
            out += "</div>\n        <form class=\"dz34-7\" method=\"POST\" action=\"/admin/tournaments/add\">\n          <input class=\"ui-input\" type=\"text\" name=\"name\" placeholder=\"";
            out += &(te("admin_field_tournament_name"));
            out += "\" required>\n          <input class=\"ui-input\" type=\"text\" name=\"sport\" placeholder=\"";
            out += &(te("admin_field_sport_example"));
            out += "\">\n          <textarea class=\"ui-input\" name=\"description\" rows=\"2\" placeholder=\"";
            out += &(te("admin_field_description_optional"));
            out += "\"></textarea>\n          <input class=\"ui-input\" type=\"number\" name=\"entry_fee\" placeholder=\"";
            out += &(te("admin_col_entry_fee"));
            out += "\">\n          <input class=\"ui-input\" type=\"number\" name=\"prize_pool\" placeholder=\"";
            out += &(te("admin_col_prize_pool"));
            out += "\">\n          <input class=\"ui-input\" type=\"number\" name=\"max_participants\" placeholder=\"";
            out += &(te("admin_field_max_participants"));
            out += "\" value=\"100\">\n          <label class=\"dz34-8\">";
            out += &(te("admin_col_start_time"));
            out += "</label>\n          <input class=\"ui-input\" type=\"datetime-local\" name=\"start_date\">\n          <label class=\"dz34-8\">";
            out += &(te("admin_col_end_time"));
            out += "</label>\n          <input class=\"ui-input\" type=\"datetime-local\" name=\"end_date\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-plus\"></i> ";
            out += &(te("admin_btn_create"));
            out += "</button>\n        </form>\n      </div>\n\n      <div class=\"ui-card\">\n        <div class=\"ui-card__head\">";
            out += &(te("admin_tournaments_all"));
            out += "</div>\n        <div class=\"dz34-9\">\n          <table class=\"ui-table ui-table--cards\">\n            <thead><tr><th>";
            out += &(te("admin_col_name"));
            out += "</th><th>";
            out += &(te("admin_col_sport"));
            out += "</th><th>";
            out += &(te("admin_col_entry_fee"));
            out += "</th><th>";
            out += &(te("admin_col_prize_pool"));
            out += "</th><th>";
            out += &(te("admin_col_participants"));
            out += "</th><th>";
            out += &(te("admin_col_status"));
            out += "</th><th class=\"dz34-10\">";
            out += &(te("admin_col_action"));
            out += "</th></tr></thead>\n            <tbody>\n              ";
            if !tours.is_empty() {
            out += "\n                ";
            for tour in &tours {
            out += "\n                  <tr>\n                    <td class=\"dz34-11\">";
            out += &(esc(get(tour,"name")));
            out += "</td>\n                    <td>";
            out += &(esc(&json!(or(get(tour,"sport"), "—"))));
            out += "</td>\n                    <td>";
            out += &(esc(get(tour,"entry_fee")));
            out += "</td>\n                    <td>";
            out += &(esc(get(tour,"prize_pool")));
            out += "</td>\n                    <td>";
            out += &(esc(get(tour,"participant_count")));
            out += "/";
            out += &(esc(get(tour,"max_participants")));
            out += "</td>\n                    <td>\n                      ";
            if get(tour,"status").as_str() == Some("live") {
            out += "<span class=\"ui-badge ui-badge--success\">";
            out += &(te("admin_status_live"));
            out += "</span>\n                      ";
            } else if get(tour,"status").as_str() == Some("upcoming") {
            out += "<span class=\"ui-badge ui-badge--warning\">";
            out += &(te("admin_status_upcoming"));
            out += "</span>\n                      ";
            } else if get(tour,"status").as_str() == Some("completed") {
            out += "<span class=\"ui-badge\">";
            out += &(te("admin_status_completed"));
            out += "</span>\n                      ";
            } else {
            out += "<span class=\"ui-badge ui-badge--danger\">";
            out += &(te("admin_btn_cancel"));
            out += "</span>";
            }
            out += "\n                    </td>\n                    <td class=\"dz34-10\">\n                      <form class=\"dz34-12\" method=\"POST\" action=\"/admin/tournaments/";
            out += &(esc(get(tour,"id")));
            out += "/status\">\n                        <select name=\"status\" class=\"ui-select dz34-13\" data-auto-submit>\n                          <option value=\"upcoming\" ";
            out += &(esc(&json!(if get(tour,"status").as_str() == Some("upcoming") { "selected" } else { "" })));
            out += ">";
            out += &(te("admin_status_upcoming"));
            out += "</option>\n                          <option value=\"live\" ";
            out += &(esc(&json!(if get(tour,"status").as_str() == Some("live") { "selected" } else { "" })));
            out += ">";
            out += &(te("admin_status_live"));
            out += "</option>\n                          <option value=\"completed\" ";
            out += &(esc(&json!(if get(tour,"status").as_str() == Some("completed") { "selected" } else { "" })));
            out += ">";
            out += &(te("admin_status_completed"));
            out += "</option>\n                          <option value=\"cancelled\" ";
            out += &(esc(&json!(if get(tour,"status").as_str() == Some("cancelled") { "selected" } else { "" })));
            out += ">";
            out += &(te("admin_btn_cancel"));
            out += "</option>\n                        </select>\n                      </form>\n                      <form class=\"dz34-12\" method=\"POST\" action=\"/admin/tournaments/";
            out += &(esc(get(tour,"id")));
            out += "/delete\" data-confirm=\"";
            out += &(te("abk_delete_short"));
            out += "\">\n                        <button class=\"ui-btn ui-btn--sm ui-btn--soft-danger\" type=\"submit\"><i class=\"fas fa-trash\"></i></button>\n                      </form>\n                    </td>\n                  </tr>\n                ";
            }
            out += "\n              ";
            } else {
            out += "\n                <tr><td colspan=\"7\"><div class=\"ui-empty\">";
            out += &(te("admin_empty_tournaments"));
            out += "</div></td></tr>\n              ";
            }
            out += "\n            </tbody>\n          </table>\n        </div>\n      </div>\n    \n  \n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out += "\n";
            out
        }
        "admin-stuck-rounds" => {
            let res = if truthy(get(&l, "result")) { get(&l, "result").clone() } else { json!({"hours": 6, "count": 0, "totalStake": 0, "unmatchable": 0, "rounds": []}) };
            let dur = |v: Option<&Value>| { let s = (js_num(v).floor()).max(0.0) as i64; let s = if js_num(v).is_nan() { 0 } else { s }; format!("{}h {:02}m", s / 3600, (s % 3600) / 60) };
            let mut rows = String::new();
            for r in get(&res, "rounds").as_array().cloned().unwrap_or_default() {
                rows += &format!("<tr class=\"\"><td class=\"\">{}</td><td class=\"\">{}</td><td class=\"font-mono break-all u-mono\">{}</td><td class=\"\">{}</td><td class=\"\">{}</td></tr>",
                    esc_html_q(get(&r, "userId")), esc_html_q(get(&r, "provider")), esc_html_q(get(&r, "roundId")), esc_html_q(get(&r, "stake")), esc_html_q(&json!(dur(r.get("stuckSeconds")))));
            }
            let badge = if js_num(res.get("count")) > 0.0 { format!("<span class=\"ui-badge ui-badge--danger\">{}</span>", esc_html_q(get(&res, "count"))) } else { "<span class=\"ui-badge ui-badge--success\">0</span>".into() };
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n  <div class=\"mb-6\">\n    <p class=\"u-text-2 mt-1 text-sm\">";
                out += &(js_replace(&t("scr_subtitle"), "{hours}", &esc_html_q(get(&res,"hours"))));
                out += "</p>\n  </div>\n  ";
                out += &(if truthy(get(&l,"loadError")) { format!("<div class=\"mb-6 px-4 py-3 u-r-card u-bg-danger-soft u-danger text-sm\">{}</div>", t("scr_load_error")) } else { String::new() });
                out += "\n  <div class=\"ui-card p-6 mb-6\">\n    <div class=\"text-sm u-text-2\">";
                out += &(t("scr_count"));
                out += "</div>\n    <div class=\"mt-2\">";
                out += &(badge);
                out += "</div>\n    <div class=\"text-xs u-text-2 mt-3\">";
                out += &(t("scr_total_stake"));
                out += ": ";
                out += &(esc_html_q(get(&res,"totalStake")));
                out += "</div>\n    ";
                out += &(if truthy(get(&res,"unmatchable")) { format!("<div class=\"text-xs u-warning mt-1\">{}: {}</div>", t("scr_unmatchable"), esc_html_q(get(&res,"unmatchable"))) } else { String::new() });
                out += "\n  </div>\n  <div class=\"ui-card overflow-x-auto\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead class=\"\"><tr>\n        <th class=\"text-left is-muted\">";
                out += &(t("scr_col_user"));
                out += "</th>\n        <th class=\"text-left is-muted\">";
                out += &(t("scr_col_provider"));
                out += "</th>\n        <th class=\"text-left is-muted\">";
                out += &(t("scr_col_round"));
                out += "</th>\n        <th class=\"text-left is-muted\">";
                out += &(t("scr_col_stake"));
                out += "</th>\n        <th class=\"text-left is-muted\">";
                out += &(t("scr_col_stuck"));
                out += "</th>\n      </tr></thead>\n      <tbody>";
                out += &(if rows.is_empty() { format!("<tr><td colspan=\"5\" class=\"text-center is-center is-muted\">{}</td></tr>", t("scr_none")) } else { rows });
                out += "</tbody>\n    </table>\n  </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "stuck-rounds", "title": t("ap5_stuck_casino_rounds"), "active": "stuck-rounds", "body": body}));
            format!("\n{out}\n")
        }
        "admin-reports" => {
            let deposits = get(&l, "deposits");
            let withdrawals = get(&l, "withdrawals");
            let bets = get(&l, "bets");
            let ggr_labels: Vec<Value> = get(&l, "ggrTrend").as_array().cloned().unwrap_or_default().iter().map(|r| json!(month_day(r.get("day")))).collect();
            let ggr_data: Vec<Value> = get(&l, "ggrTrend").as_array().cloned().unwrap_or_default().iter().map(|r| js_num_value(js_num(r.get("ggr")))).collect();
            let user_labels: Vec<Value> = get(&l, "userTrend").as_array().cloned().unwrap_or_default().iter().map(|r| json!(month_day(r.get("day")))).collect();
            let user_data: Vec<Value> = get(&l, "userTrend").as_array().cloned().unwrap_or_default().iter().map(|r| get(r, "count").clone()).collect();
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6\">\n        <h2 class=\"text-2xl font-semibold\">";
                out += &(t("ap5_reports_analytics"));
                out += "</h2>\n        <form method=\"GET\" action=\"/admin/reports\" class=\"flex items-center gap-2 text-sm\">\n            <input type=\"date\" name=\"from\" value=\"";
                out += &(esc_html_q(get(&l,"from")));
                out += "\" class=\"ui-input\">\n            <span class=\"u-text-2\">";
                out += &(t("arp_from"));
                out += "</span>\n            <input type=\"date\" name=\"to\" value=\"";
                out += &(esc_html_q(get(&l,"to")));
                out += "\" class=\"ui-input\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("ash_filter"));
                out += "</button>\n        </form>\n    </div>\n\n    <div class=\"grid grid-cols-1 md:grid-cols-4 gap-5 mb-6\">\n        <div class=\"ui-card p-5\"><p class=\"text-xs u-text-2\">";
                out += &(t("arp_total_deposit"));
                out += "</p><p class=\"text-2xl font-bold u-success mt-1\">৳ ";
                out += &(locale_num(deposits.get("total"), true));
                out += "</p><p class=\"text-xs u-text-2 mt-1\">";
                out += &(js_replace(&t("adm_cnt_unit"), "{n}", &string_of(deposits.get("cnt"))));
                out += "</p></div>\n        <div class=\"ui-card p-5\"><p class=\"text-xs u-text-2\">";
                out += &(t("arp_total_withdraw"));
                out += "</p><p class=\"text-2xl font-bold u-danger mt-1\">৳ ";
                out += &(locale_num(withdrawals.get("total"), true));
                out += "</p><p class=\"text-xs u-text-2 mt-1\">";
                out += &(js_replace(&t("adm_cnt_unit"), "{n}", &string_of(withdrawals.get("cnt"))));
                out += "</p></div>\n        <div class=\"ui-card p-5\"><p class=\"text-xs u-text-2\">";
                out += &(t("arp_net_revenue"));
                out += "</p><p class=\"text-2xl font-bold ";
                out += &(if js_num(l.get("netRevenue")) >= 0.0 { "u-success" } else { "u-danger" });
                out += " mt-1\">৳ ";
                out += &(locale_num(l.get("netRevenue"), true));
                out += "</p><p class=\"text-xs u-text-2 mt-1\">";
                out += &(js_replace(&t("adm_bets_cnt_unit"), "{n}", &string_of(bets.get("cnt"))));
                out += "</p></div>\n        <div class=\"ui-card p-5\"><p class=\"text-xs u-text-2\">";
                out += &(t("arp_new_users"));
                out += "</p><p class=\"text-2xl font-bold mt-1\">";
                out += &(locale_num(l.get("newUsers"), true));
                out += "</p><p class=\"text-xs u-text-2 mt-1\">";
                out += &(js_replace(&js_replace(&t("adm_date_range"), "{from}", &string_of(l.get("from"))), "{to}", &string_of(l.get("to"))));
                out += "</p></div>\n    </div>\n\n    <div class=\"grid grid-cols-1 lg:grid-cols-2 gap-6\">\n        <div class=\"ui-card p-6\">\n            <h4 class=\"font-semibold mb-4\">";
                out += &(t("ap5_ggr_trend"));
                out += "</h4>\n            <canvas id=\"ggrChart\" height=\"120\"></canvas>\n        </div>\n        \n        <div class=\"ui-card p-6\">\n            <h4 class=\"font-semibold mb-4\">";
                out += &(t("ap5_user_growth"));
                out += "</h4>\n            <canvas id=\"userChart\" height=\"120\"></canvas>\n        </div>\n    </div>\n</div>\n\n<script src=\"/js/vendor/chart.umd.min.js\"></script>\n<script type=\"application/json\" id=\"admin-reportsConfig\">";
                out += &(js_json(&json!({"ggrLabels": ggr_labels, "ggrData": ggr_data, "userLabels": user_labels, "userData": user_data})).replace('<', "\\u003c"));
                out += "</script>\n<script src=\"/js/views/admin-reports.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "reports", "title": t("ap5_reports_analytics"), "active": "reports", "body": body}));
            format!("\n{out}\n")
        }
        "admin-bot-ip-rules" => {
            let rules = get(&l, "rules").as_array().cloned().unwrap_or_default();
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-4xl mx-auto\">\n  <div class=\"flex items-center justify-between mb-5\">\n    <a href=\"/admin/bot-monitoring\" class=\"text-sm u-text-2\"><i class=\"fas fa-arrow-left\"></i> ";
                out += &(t("abi_back_dash"));
                out += "</a>\n  </div>\n\n  <div class=\"ui-card p-5 mb-6\">\n    <p class=\"text-sm font-bold u-text-1 mb-3\">";
                out += &(t("abi_add_rule"));
                out += "</p>\n    <form method=\"POST\" action=\"/admin/bot-monitoring/ip-rules\" class=\"grid grid-cols-1 md:grid-cols-4 gap-2\">\n      <input type=\"text\" name=\"ip\" placeholder=\"";
                out += &(t("abi_ip_placeholder"));
                out += "\" required class=\"ui-input md:col-span-2\">\n      <select name=\"type\" class=\"ui-select\">\n        <option value=\"block\">";
                out += &(t("ap5_block"));
                out += "</option>\n        <option value=\"whitelist\">";
                out += &(t("ap5_whitelist"));
                out += "</option>\n      </select>\n      <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("abi_add"));
                out += "</button>\n      <input type=\"text\" name=\"reason\" placeholder=\"";
                out += &(t("abi_reason_placeholder"));
                out += "\" class=\"ui-input md:col-span-4\">\n    </form>\n  </div>\n\n  <div class=\"ui-card overflow-x-auto\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead><tr class=\"text-left is-muted\">\n        <th class=\"\">IP</th><th class=\"\">";
                out += &(t("abi_col_type"));
                out += "</th><th class=\"\">";
                out += &(t("abi_col_reason"));
                out += "</th><th class=\"\">";
                out += &(t("abi_col_added_by"));
                out += "</th><th class=\"\">";
                out += &(t("abi_col_date"));
                out += "</th><th class=\"\">";
                out += &(t("abi_col_action"));
                out += "</th>\n      </tr></thead>\n      <tbody>\n        ";
                out += &({ let rows = { let mut out = String::new(); for r in &rules {
                    out += "\n          <tr class=\"\">\n            <td class=\"font-mono u-mono\">";
            out += &(esc_html_q(get(r,"ip")));
                    out += "</td>\n            <td class=\"\">";
            out += &(if get(r,"type").as_str() == Some("block") { format!("<span class=\"u-danger font-bold\">{}</span>", t("ap5_block")) } else { format!("<span class=\"u-success font-bold\">{}</span>", t("ap5_whitelist")) });
                    out += "</td>\n            <td class=\"is-muted\">";
            out += &(esc_html_q(&json!(or(get(r,"reason"), "-"))));
                    out += "</td>\n            <td class=\"is-muted\">";
            out += &(esc_html_q(&json!(or(get(r,"created_by"), "-"))));
                    out += "</td>\n            <td class=\"whitespace-nowrap is-muted is-nowrap\">";
            out += &(us_dhaka(r.get("created_at")));
                    out += "</td>\n            <td class=\"\">\n              <form method=\"POST\" action=\"/admin/bot-monitoring/ip-rules/";
            out += &(encode_uri(&text(get(r,"ip"))));
                    out += "/remove\" data-confirm=\"";
            out += &(js_replace(&t("abi_remove_confirm"), "{ip}", &esc_html_q(get(r,"ip"))));
                    out += "\">\n                <button type=\"submit\" class=\"u-text-2 text-xs font-bold\"><i class=\"fas fa-trash\"></i> ";
            out += &(t("abi_remove"));
                    out += "</button>\n              </form>\n            </td>\n          </tr>\n        ";
                    } out }; if rows.is_empty() { format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("abi_no_rules")) } else { rows } });
                out += "\n      </tbody>\n    </table>\n  </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "bot-ip-rules", "title": t("ap5_ip_block_whitelist"), "active": "bot-monitoring", "body": body}));
            format!("\n{out}\n")
        }
        "admin-roles-matrix" => {
            let roles = get(&l, "roles").as_array().cloned().unwrap_or_default();
            let all_perms: Vec<Value> = get(&l, "permissionGroups").as_object().map(|o| o.values().flat_map(|v| v.as_array().cloned().unwrap_or_default()).collect()).unwrap_or_default();
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-full mx-auto\">\n  <div class=\"flex items-center justify-between mb-5\">\n    <a href=\"/admin/roles\" class=\"text-sm u-text-2\"><i class=\"fas fa-arrow-left\"></i> ";
                out += &(t("arm_back_roles"));
                out += "</a>\n  </div>\n\n  <div class=\"ui-card p-4 mb-6\">\n    <p class=\"text-sm font-bold u-text-1 mb-2\">⚡ ";
                out += &(t("arm_bulk"));
                out += "</p>\n    <form method=\"POST\" action=\"/admin/roles/bulk-permission-update\" class=\"flex flex-wrap gap-2 items-center\">\n      <select name=\"perm_key\" required class=\"ui-select\">\n        ";
                out += &({ let mut out = String::new(); for p in &all_perms {
                    out += "<option value=\"";
            out += &(text(get(p,"key")));
                    out += "\">";
            out += &(esc_html_q(get(p,"label")));
                    out += "</option>";
                    } out });
                out += "\n      </select>\n      <select name=\"perm_value\" required class=\"ui-select\">\n        <option value=\"true\">✅ ";
                out += &(t("arm_enable"));
                out += "</option>\n        <option value=\"false\">🚫 ";
                out += &(t("arm_disable"));
                out += "</option>\n      </select>\n      <select name=\"role_ids\" multiple required class=\"ui-select min-w-[220px]\" size=\"4\">\n        ";
                out += &({ let mut out = String::new(); for r in roles.iter().filter(|r| get(r,"key").as_str() != Some("super_admin")) {
                    out += "<option value=\"";
            out += &(text(get(r,"id")));
                    out += "\">";
            out += &(esc_html_q(get(r,"name")));
                    out += "</option>";
                    } out });
                out += "\n      </select>\n      <button type=\"submit\" class=\"ui-btn ui-btn--secondary self-start\"><i class=\"fas fa-bolt\"></i> ";
                out += &(t("arm_apply"));
                out += "</button>\n      <span class=\"text-xs u-text-2 self-center\">";
                out += &(t("arm_multi_hint"));
                out += "</span>\n    </form>\n  </div>\n\n  <div class=\"ui-card overflow-x-auto\">\n    <table class=\"ui-table ui-table--cards\">\n      <thead>\n        <tr class=\"text-left\">\n          <th class=\"sticky left-0\">";
                out += &(t("ap5_permission"));
                out += "</th>\n          ";
                out += &({ let mut out = String::new(); for r in &roles {
                    out += "<th class=\"text-center whitespace-nowrap is-center is-nowrap\">";
            out += &(esc_html_q(get(r,"name")));
                    out += "</th>";
                    } out });
                out += "\n        </tr>\n      </thead>\n      <tbody>\n        ";
                out += &({ let mut out = String::new(); for p in &all_perms {
                    out += "\n          <tr class=\"\">\n            <td class=\"sticky left-0\">";
            out += &(esc_html_q(get(p,"label")));
                    out += "</td>\n            ";
                    out += &({ let mut out = String::new(); for r in &roles { out += &format!("<td class=\"text-center is-center\">{}</td>", if truthy(get(get(r,"permissions"), &text(get(p,"key")))) { "<span class=\"u-success font-bold\">✅</span>" } else { "<span class=\"u-text-2\">—</span>" }); } out });
                    out += "\n          </tr>\n        ";
                    } out });
                out += "\n      </tbody>\n    </table>\n  </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "roles-matrix", "title": t("ap5_permission_matrix"), "active": "roles", "body": body}));
            format!("\n{out}\n")
        }
        "admin-notifications" => {
            let history = get(&l, "history").as_array().cloned().unwrap_or_default();
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-4xl mx-auto space-y-6\">\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 mb-4\">📢 ";
                out += &(t("ano_broadcast_new"));
                out += "</h3>\n        <p class=\"text-sm u-text-2 mb-4\">";
                out += &(js_replace(&t("ano_broadcast_desc"), "{n}", &string_of(l.get("totalUsers"))));
                out += " — ";
                out += &(t("adm_broadcast_online_note"));
                out += "</p>\n\n        <form method=\"POST\" action=\"/admin/notifications/broadcast\" class=\"space-y-4\">\n            <div>\n                <label class=\"block text-sm font-medium mb-1.5 u-text-1\">";
                out += &(t("ano_title"));
                out += "</label>\n                <input type=\"text\" name=\"title\" required maxlength=\"150\"\n                    class=\"ui-input w-full\"\n                    placeholder=\"";
                out += &(t("ano_title_placeholder"));
                out += "\">\n            </div>\n            <div>\n                <label class=\"block text-sm font-medium mb-1.5 u-text-1\">";
                out += &(t("ano_message"));
                out += "</label>\n                <textarea name=\"message\" rows=\"3\" required maxlength=\"500\"\n                    class=\"ui-textarea w-full\"\n                    placeholder=\"";
                out += &(t("ano_message_placeholder"));
                out += "\"></textarea>\n            </div>\n            <div>\n                <label class=\"block text-sm font-medium mb-1.5 u-text-1\">";
                out += &(t("ano_type"));
                out += "</label>\n                <select name=\"type\" class=\"ui-select w-full\">\n                    <option value=\"announcement\">";
                out += &(t("ap5_announcement"));
                out += "</option>\n                    <option value=\"system\">";
                out += &(t("ap5_system_2"));
                out += "</option>\n                    <option value=\"info\">";
                out += &(t("ap5_info"));
                out += "</option>\n                    <option value=\"success\">";
                out += &(t("ap5_success_2"));
                out += "</option>\n                    <option value=\"error\">";
                out += &(t("ap5_warning_2"));
                out += "</option>\n                </select>\n            </div>\n            <button type=\"submit\" data-confirm=\"";
                out += &(t("ano_send_confirm"));
                out += "\"\n                class=\"ui-btn ui-btn--primary gap-2\">\n                <i class=\"fas fa-paper-plane\"></i> ";
                out += &(t("ano_send_all"));
                out += "\n            </button>\n        </form>\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 border-b pb-3 mb-4\">";
                out += &(t("ano_history"));
                out += "</h3>\n        <div class=\"overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead><tr class=\"text-left is-muted\">\n                <th class=\"\">";
                out += &(t("ano_title"));
                out += "</th><th class=\"\">";
                out += &(t("ano_message"));
                out += "</th><th class=\"\">";
                out += &(t("ano_type"));
                out += "</th>\n                <th class=\"\">";
                out += &(t("ano_col_recipients"));
                out += "</th><th class=\"\">";
                out += &(t("ano_col_sender"));
                out += "</th><th class=\"\">";
                out += &(t("ano_col_time"));
                out += "</th>\n            </tr></thead>\n            <tbody>";
                out += &({ let rows = { let mut out = String::new(); for h in &history {
                    out += "\n                <tr class=\"\">\n                    <td class=\"\">";
            out += &(esc_html_q(get(h,"title")));
                    out += "</td>\n                    <td class=\"max-w-xs truncate is-muted\">";
            out += &(esc_html_q(get(h,"message")));
                    out += "</td>\n                    <td class=\"\"><span class=\"ui-badge ui-badge--neutral\">";
            out += &(esc_html_q(get(h,"type")));
                    out += "</span></td>\n                    <td class=\"\">";
            out += &(text(get(h,"recipient_count")));
                    out += "</td>\n                    <td class=\"is-muted\">";
            out += &(esc_html_q(&json!(or(get(h,"admin_username"), "-"))));
                    out += "</td>\n                    <td class=\"is-muted\">";
            out += &(locale_date(h.get("created_at"), true));
                    out += "</td>\n                </tr>\n            ";
                    } out }; if rows.is_empty() { format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("ano_none")) } else { rows } });
                out += "</tbody>\n        </table>\n        </div>\n    </div>\n</div>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "notifications", "title": t("ano_page_title"), "active": "notifications", "body": body}));
            format!("\n{out}\n")
        }
        "admin-roles" => {
            let roles = get(&l, "roles").as_array().cloned().unwrap_or_default();
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-6xl mx-auto\">\n  <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n    <div>\n      <p class=\"text-sm u-text-2\">";
                out += &(t("aro_subtitle"));
                out += "</p>\n    </div>\n    <div class=\"flex gap-2 flex-wrap\">\n      <a href=\"/admin/roles/matrix\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-table-cells\"></i> ";
                out += &(t("ap5_permission_matrix"));
                out += "</a>\n      <a href=\"/admin/user-roles\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-users-gear\"></i> ";
                out += &(t("ap5_user_role_assignment"));
                out += "</a>\n      <a href=\"/admin/roles/export\" class=\"ui-btn ui-btn--soft-success\"><i class=\"fas fa-download\"></i> ";
                out += &(t("ap5_export"));
                out += "</a>\n      <form method=\"POST\" action=\"/admin/roles/import\" enctype=\"multipart/form-data\" data-file-form class=\"flex items-center gap-1\">\n        <input type=\"file\" name=\"file\" accept=\".json\" required class=\"text-xs w-40\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\"><i class=\"fas fa-upload\"></i> ";
                out += &(t("ap5_import"));
                out += "</button>\n      </form>\n    </div>\n  </div>\n\n  ";
                out += &(if truthy(get(&l,"error")) { format!("<div class=\"ui-alert ui-alert--danger mb-4\">{}</div>", esc_html_q(get(&l,"error"))) } else { String::new() });
                out += "\n\n  <div class=\"ui-card p-5 mb-6\">\n    <p class=\"text-sm font-bold u-text-1 mb-3\">";
                out += &(t("aro_new_custom"));
                out += "</p>\n    <form method=\"POST\" action=\"/admin/roles\" class=\"grid grid-cols-1 md:grid-cols-3 gap-2\">\n      <input type=\"text\" name=\"name\" placeholder=\"";
                out += &(t("aro_name_placeholder"));
                out += "\" required class=\"ui-input md:col-span-1\">\n      <input type=\"text\" name=\"description\" placeholder=\"";
                out += &(t("aro_desc_placeholder"));
                out += "\" class=\"ui-input md:col-span-1\">\n      <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">";
                out += &(t("aro_create"));
                out += "</button>\n    </form>\n  </div>\n\n  <div class=\"grid grid-cols-1 md:grid-cols-2 gap-4\">\n    ";
                out += &({ let rows = { let mut out = String::new(); for role in &roles {
                    out += "\n      <div class=\"ui-card p-5\">\n        <div class=\"flex items-start justify-between\">\n          <div>\n            <div class=\"flex items-center gap-2\">\n              <h3 class=\"font-bold u-text-1\">";
            out += &(esc_html_q(get(role,"name")));
                    out += "</h3>\n              ";
            out += &(if truthy(get(role,"is_system")) { format!("<span class=\"ui-badge ui-badge--neutral\">{}</span>", t("ap5_system")) } else { format!("<span class=\"ui-badge ui-badge--brand\">{}</span>", t("ap5_custom")) });
                    out += "\n            </div>\n            <p class=\"text-xs u-text-2 font-mono mt-0.5\">";
            out += &(esc_html_q(get(role,"key")));
                    out += "</p>\n            <p class=\"text-xs u-text-2 mt-1.5\">";
            out += &(esc_html_q(&json!(or(get(role,"description"), "—"))));
                    out += "</p>\n            <p class=\"text-xs u-text-2 mt-1.5\"><i class=\"fas fa-users\"></i> ";
            out += &(js_replace(&t("aro_user_count"), "{n}", &string_of(role.get("user_count"))));
                    out += "</p>\n          </div>\n        </div>\n        <div class=\"flex gap-2 mt-4 flex-wrap\">\n          <a href=\"/admin/roles/";
            out += &(text(get(role,"id")));
                    out += "/edit\" class=\"ui-btn ui-btn--secondary ui-btn--sm\"><i class=\"fas fa-pen\"></i> ";
            out += &(t("ap5_edit"));
                    out += "</a>\n          <form method=\"POST\" action=\"/admin/roles/";
            out += &(text(get(role,"id")));
                    out += "/clone\" class=\"inline-flex gap-1\">\n            <input type=\"hidden\" name=\"name\" value=\"";
            out += &(esc_html_q(get(role,"name")));
                    out += " (Copy)\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-warning ui-btn--sm\"><i class=\"fas fa-copy\"></i> ";
            out += &(t("ap5_clone"));
                    out += "</button>\n          </form>\n          ";
            out += &(if truthy(get(role,"is_system")) { String::new() } else { format!("\n          <form method=\"POST\" action=\"/admin/roles/{}/delete\" data-confirm=\"{}\" class=\"inline-flex\">\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\"><i class=\"fas fa-trash\"></i> {}</button>\n          </form>", text(get(role,"id")), js_replace(&t("aro_delete_confirm"), "{name}", &esc_html_q(get(role,"name"))), t("ap5_delete")) });
                    out += "\n        </div>\n      </div>\n    ";
                    } out }; if rows.is_empty() { format!("<p class=\"u-text-2 text-center py-10 col-span-2\">{}</p>", t("aro_no_roles")) } else { rows } });
                out += "\n  </div>\n</div>\n<script src=\"/js/views/admin-file-form.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "roles", "title": t("ap5_roles_permissions"), "active": "roles", "body": body}));
            format!("\n{out}\n")
        }
        "admin-support" => {
            let tickets = get(&l, "tickets").as_array().cloned().unwrap_or_default();
            let mut tickets_html = String::new();
            for ticket in &tickets {
                tickets_html += &format!("<div class=\"px-4 py-3.5 mx-1 mb-1 u-r-card cursor-pointer border border-transparent u-hover-bg\" data-ticket-id=\"{}\" id=\"ticket-item-{}\">",
                    num_str(js_num(ticket.get("userId"))), num_str(js_num(ticket.get("userId"))));
                tickets_html += &format!("<div class=\"flex justify-between\"><div class=\"font-semibold text-sm\">{}</div>", esc_html_q(get(ticket, "username")));
                tickets_html += &format!("<div class=\"text-[10px] px-2 py-0.5 rounded {}\">{}</div></div>",
                    if get(ticket, "status").as_str() == Some("Open") { "u-bg-warning-soft u-warning" } else { "u-bg-success-soft u-success" }, esc_html_q(get(ticket, "status")));
                tickets_html += &format!("<div class=\"text-xs u-text-2 mt-1 line-clamp-1\">{}</div></div>",
                    esc_html_q(&json!(slice_utf16(&or(get(ticket, "lastMessage"), ""), 60))));
            }
            if tickets_html.is_empty() { tickets_html = format!("<div class=\"text-center u-text-2 py-10 text-sm\">{}</div>", t("asu_no_tickets")); }
            let tickets_data: Vec<Value> = tickets.iter().map(|ticket| {
                let mut m = serde_json::Map::new();
                for k in ["userId", "username", "status"] { if let Some(v) = ticket.get(k) { m.insert(k.into(), v.clone()); } }
                Value::Object(m)
            }).collect();
            let cur_page = if l.get("page").is_some() { js_num(l.get("page")) } else { 1.0 };
            let cur_total = if l.get("totalPages").is_some() { js_num(l.get("totalPages")) } else { 1.0 };
            let cur_search = if l.get("search").is_some() { text(get(&l, "search")) } else { String::new() };
            let body = { let mut out = String::new();
                out += "\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex justify-between mb-6\">\n        <div>\n            <h2 class=\"text-2xl font-semibold\">";
                out += &(t("ap5_support_tickets"));
                out += "</h2>\n            <p class=\"text-sm u-text-2\">";
                out += &(or(get(&l,"openCount"), "0"));
                out += " open tickets · ";
                out += &(js_replace(&t("asu_total_tickets"), "{n}", &or(get(&l,"total"), "0")));
                out += "</p>\n        </div>\n    </div>\n\n    <div class=\"grid grid-cols-1 lg:grid-cols-12 gap-5\">\n        <div class=\"ui-card lg:col-span-5 p-1\">\n            <form method=\"GET\" action=\"/admin/support\" class=\"p-4\">\n                <input type=\"text\" name=\"search\" value=\"";
                out += &(esc_html_q(&json!(cur_search)));
                out += "\" placeholder=\"";
                out += &(t("asu_search"));
                out += "\" class=\"ui-input w-full mb-4\" data-filter-tickets>\n            </form>\n            <div id=\"ticketsList\" class=\"max-h-[520px] overflow-auto px-2\">";
                out += &(tickets_html);
                out += "</div>\n            <div class=\"flex items-center justify-center gap-2 py-3 border-t u-border text-xs\">\n                ";
                out += &(if cur_page > 1.0 { format!("<a class=\"ui-btn ui-btn--secondary ui-btn--sm\" href=\"/admin/support?page={}&search={}\">← {}</a>", num_str(cur_page - 1.0), encode_uri(&cur_search), t("asu_prev")) } else { String::new() });
                out += "\n                <span class=\"u-text-2\">";
                out += &(js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &num_str(cur_page)), "{pages}", &num_str(cur_total)));
                out += "</span>\n                ";
                out += &(if cur_page < cur_total { format!("<a class=\"ui-btn ui-btn--secondary ui-btn--sm\" href=\"/admin/support?page={}&search={}\">{} →</a>", num_str(cur_page + 1.0), encode_uri(&cur_search), t("asu_next")) } else { String::new() });
                out += "\n            </div>\n        </div>\n\n        <div class=\"ui-card lg:col-span-7 flex flex-col h-[580px]\">\n            <div id=\"chatHeader\" class=\"px-6 py-4 border-b flex items-center justify-between\">\n                <div class=\"flex items-center gap-3\">\n                    <div class=\"w-9 h-9 u-bg-elevated u-r-card flex-shrink-0\"></div>\n                    <div>\n                        <div id=\"chatUserName\" class=\"font-semibold\">";
                out += &(t("asu_pick_ticket"));
                out += "</div>\n                        <div id=\"chatUserId\" class=\"text-xs u-text-2\"></div>\n                    </div>\n                </div>\n                <button data-support-action=\"resolve\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">";
                out += &(t("ap5_mark_as_resolved"));
                out += "</button>\n            </div>\n            <div id=\"chatMessages\" class=\"flex-1 p-6 overflow-auto space-y-4 text-sm u-bg-subtle\"></div>\n            <div class=\"p-4 border-t flex gap-2\">\n                <input id=\"replyInput\" type=\"text\" placeholder=\"";
                out += &(t("ap5_type_your_reply"));
                out += "\" class=\"ui-input flex-1\">\n                <button data-support-action=\"reply\" class=\"ui-btn ui-btn--primary\">";
                out += &(t("ap5_send"));
                out += "</button>\n            </div>\n        </div>\n    </div>\n</div>\n\n<script type=\"application/json\" id=\"admin-supportConfig\">";
                out += &(js_json(&json!({"tickets": tickets_data})).replace('<', "\\u003c"));
                out += "</script>\n<script src=\"/js/views/admin-support.js\"></script>\n";
                out };
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "support", "title": t("ap5_support_tickets"), "active": "support", "body": body}));
            format!("\n{out}\n")
        }
        "data-table" | "admin-transactions" | "admin-bets" | "admin-users" | "payment-summary" | "admin-game-providers" | "admin-user-detail" | "admin-login-history" | "admin-sentry-status" | "admin-bot-monitoring" | "admin-cache" | "admin-api-keys" | "admin-notification-templates" | "admin-queue-dlq" => render_dt_batch(root, name, &l, lang, stamp, &t, &te),
        "accumulator" | "my-bets" | "partials-announcements" | "partials-floating-promo" | "partials-footer" | "partials-header" | "partials-sidebar" | "partials-tournament-showcase" | "profile-share" | "profile-streak" | "profile-wheel" | "promotions" => views_user::night1::render(root, name, &l, lang, stamp, &t, &te),
        "agent-partials-shell" | "agent-user" => views_agent::night1::render(root, name, &l, lang, stamp, &t, &te),
        "admin-announcements" | "admin-game-provider-setup" | "admin-payment-methods" | "admin-queue-jobs" => views_admin::night1::render(root, name, &l, lang, stamp, &t, &te),
        "coins" | "extra-invitation" | "index" | "profile" | "profile-history" | "registration" => views_user::night2::render(root, name, &l, lang, stamp, &t, &te),
        "payment-admin" | "payment-deposits" | "payment-history" => views_payment::night2::render(root, name, &l, lang, stamp, &t, &te),
        "admin-games" | "admin-notification-template-form" | "admin-referrals" | "admin-settings" => views_admin::night2::render(root, name, &l, lang, stamp, &t, &te),
        "admin-backups" | "admin-cron-jobs" | "admin-duplicate-accounts" | "admin-fraud-logs" | "admin-integrations" | "admin-matches" | "admin-system-settings" => views_admin::night3::render(root, name, &l, lang, stamp, &t, &te),
        "agent-panel" => views_agent::night3::render(root, name, &l, lang, stamp, &t, &te),
        "payment-wallet" => views_payment::night3::render(root, name, &l, lang, stamp, &t, &te),
        "extra-promotion" | "profile-modals-referral" | "profile-security" | "tournaments" => views_user::night3::render(root, name, &l, lang, stamp, &t, &te),
        "games-lobby" | "matches" | "notifications" | "profile-badges" | "profile-cards" | "profile-contest" | "profile-periodic" | "profile-rewards" | "profile-vip" => views_user::night4::render(root, name, &l, lang, stamp, &t, &te),
        "admin-agent-detail" | "admin-analytics" | "admin-bot-logs" | "admin-deposits" | "admin-popups" => views_admin::night4::render(root, name, &l, lang, stamp, &t, &te),
        "admin-audit-logs" | "admin-fraud-monitoring" | "admin-password-resets" | "admin-security-overview" | "admin-system-diagnostics" | "admin-telegram" | "admin-withdrawals" | "admin-sms-deposit" => views_admin::night5::page(root, name, &l, locals_json, lang, stamp, &table, &t, &te).unwrap_or_default(),
        "payment-admin-payment-methods" => views_payment::night5::page(root, name, &l, locals_json, lang, stamp, &table, &t, &te).unwrap_or_default(),
        "login" => views_user::night5_auth::page(root, name, &l, locals_json, lang, stamp, &table, &t, &te).unwrap_or_default(),
        "profile-support" | "profile-referral" => views_user::night5_profile::page(root, name, &l, locals_json, lang, stamp, &table, &t, &te).unwrap_or_default(),
        "sports-index" | "match-detail" => views_user::night5_sports::page(root, name, &l, locals_json, lang, stamp, &table, &t, &te).unwrap_or_default(),
        "payment-withdraw" => views_payment::night7::render(root, name, &l, lang, stamp, &t, &te),
        "profile-cashback" | "profile-freebet" | "profile-index" | "profile-responsible" => views_user::night7_profile::render(root, name, &l, lang, stamp, &t, &te),
        "help-center" | "news" | "predictions" => views_user::night7_public::render(root, name, &l, lang, stamp, &t, &te),
        "admin-contest-payouts" | "admin-localization" | "admin-security-status" | "admin-diagnostics" | "admin-tickets" | "admin-markets" | "admin-dashboard" => views_admin::night6::render_night6(root, name, &l, lang, stamp, &table, &t, &te),
        "leaderboard" | "tournament-detail" | "profile-chat" | "profile-login-history" | "profile-loyalty" | "profile-missions" => views_user::night6::render_night6(root, name, &l, lang, stamp, &table, &t, &te),
        "payment-deposit" => views_payment::night6::render_night6(root, name, &l, lang, stamp, &table, &t, &te),
        "admin-agents" | "admin-api-logs" | "admin-chat" | "admin-feature-flags" | "admin-leaderboard" | "admin-logs" | "admin-vip" => views_admin::night7::render(root, name, &l, lang, stamp, &t, &te),
        _ => String::new(),
    }
}

/// data-table ও তার dependent পেজ — আলাদা function, নইলে render()-এর stack frame overflow হয়
#[inline(never)]
fn render_dt_batch(root: &Path, name: &str, l: &Value, lang: &str, stamp: &str,
                   t: &dyn Fn(&str) -> String, te: &dyn Fn(&str) -> String) -> String {
    let l = l.clone();
    match name {
        "data-table" => {
            let rows = get(&l, "dtRows").as_array().cloned().unwrap_or_default();
            // render/dir ফাংশন JSON-এ আসে না; যেসব পেজের লাগে তারা Rust-এই data_table ডাকে
            let cols: Vec<DtCol> = get(&l, "dtColumns").as_array().cloned().unwrap_or_default().iter().map(|c| DtCol {
                key: Box::leak(text(get(c, "key")).into_boxed_str()),
                label: text(get(c, "label")),
                typ: Box::leak(text(get(c, "type")).into_boxed_str()),
                align: Box::leak(text(get(c, "align")).into_boxed_str()),
                sortable: truthy(get(c, "sortable")), primary: truthy(get(c, "primary")),
                actions: truthy(get(c, "actions")), muted: truthy(get(c, "muted")), nowrap: truthy(get(c, "nowrap")),
                head_html: if truthy(get(c, "headHtml")) { Some(text(get(c, "headHtml"))) } else { None },
                dir: get(c, "dir").as_str().map(|s| &*Box::leak(s.to_string().into_boxed_str())),
                cells: None,
            }).collect();
            data_table(root, &l, lang, stamp, &t, &l, &rows, &cols)
        }
        "admin-transactions" => {
            let rows: Vec<Value> = get(&l, "transactions").as_array().cloned().unwrap_or_default().iter().map(|tx| {
                let amt = js_num(tx.get("amount"));
                let amt = if amt.is_nan() { 0.0 } else { amt };
                let signed = if get(tx, "type").as_str() == Some("withdraw") { -amt.abs() } else { amt.abs() };
                merged(tx, json!({"signed": signed}))
            }).collect();
            let mut out = admin_layout(root, &l, lang, stamp, json!({"part": "open", "pageId": "transactions",
                "title": t("ap5_all_transactions"), "active": "transactions"}));
            out += "\n\n";
            let spec = json!({"dtId": "txn-table", "dtCaption": t("ap5_all_transactions"),
                "dtSearch": {"placeholder": t("atr_search")}, "dtSticky": false,
                "dtChips": [{"label": t("adash_type_deposit"), "value": "deposit"}, {"label": t("adash_type_withdraw"), "value": "withdraw"}],
                "dtChipKey": "type",
                "dtPager": {"page": get(&l, "page"), "total": get(&l, "totalPages"), "base": "/admin/transactions", "query": {}},
                "dtFootHtml": esc_html_q(&json!(js_replace(&js_replace(&js_replace(&t("atr_summary"),
                    "{n}", &fmt_num(&json!(if truthy(get(&l, "total")) { get(&l, "total").clone() } else { json!(0) }), 0)),
                    "{page}", &text(&json!(or(get(&l, "page"), "1")))),
                    "{pages}", &text(&json!(or(get(&l, "totalPages"), "1")))))),
                "dtEmpty": {"icon": "fa-receipt", "title": t("atr_no_txn"), "text": Value::Null}});
            let cols = vec![
                DtCol { typ: "trx", ..dtc("transaction_id", t("ap5_txn_id")) },
                DtCol { primary: true, sortable: true, cells: Some(rows.iter().map(|tx| {
                    if truthy(get(tx, "user_id")) {
                        format!("<a class=\"u-strong\" href=\"/admin/users/{}\">{}</a>",
                            num_str(js_num(tx.get("user_id"))),
                            esc_html_q(&json!(or(get(tx, "username"), &format!("#{}", text(get(tx, "user_id")))))))
                    } else { esc_html_q(&json!(or(get(tx, "username"), "—"))) }
                }).collect()), ..dtc("username", t("ap5_user")) },
                DtCol { cells: Some(rows.iter().map(|tx| {
                    if get(tx, "type").as_str() == Some("withdraw") {
                        format!("<span class=\"ui-badge ui-badge--danger\"><i class=\"fas fa-arrow-up\" aria-hidden=\"true\"></i>{}</span>", esc_html_q(&json!(t("adash_type_withdraw"))))
                    } else {
                        format!("<span class=\"ui-badge ui-badge--success\"><i class=\"fas fa-arrow-down\" aria-hidden=\"true\"></i>{}</span>", esc_html_q(&json!(t("adash_type_deposit"))))
                    }
                }).collect()), ..dtc("type", t("ap5_type")) },
                DtCol { typ: "money", align: "right", sortable: true, dir: Some("auto"), ..dtc("signed", t("ap5_amount")) },
                DtCol { typ: "badge", ..dtc("status", t("ap5_status")) },
                DtCol { typ: "date", sortable: true, ..dtc("created_at", t("ap5_date")) },
            ];
            out += &data_table(root, &l, lang, stamp, &t, &spec, &rows, &cols);
            out += "\n\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-bets" => {
            let st = or(get(&l, "status"), "");
            let bets = get(&l, "bets").as_array().cloned().unwrap_or_default();
            let mut out = admin_layout(root, &l, lang, stamp, json!({"part": "open",
                "title": t("anav_tab_all_bets"), "active": "bets"}));
            out += &format!("\n\n<section class=\"u-grid u-grid--kpi u-mb-5\" aria-label=\"{}\">\n  ", te("abet_summary"));
            let chip = |v: &str, k: &str| json!({"label": t(k),
                "href": format!("/admin/bets{}", if v.is_empty() { String::new() } else { format!("?status={v}") }),
                "active": st == v});
            for kpi in [
                json!({"kpiLabel": t("abet_kpi_ggr"), "kpiValue": get(&l, "todayGgr"), "kpiFormat": "money", "kpiSub": t("abet_kpi_ggr_sub"), "kpiIcon": "fa-chart-line", "kpiHero": true}),
                json!({"kpiLabel": t("abet_kpi_stake"), "kpiValue": get(&l, "todayStake"), "kpiFormat": "money", "kpiSub": t("abet_kpi_own_sports"), "kpiIcon": "fa-coins", "kpiIconTone": "gold"}),
                json!({"kpiLabel": t("abet_kpi_pending"), "kpiValue": get(&l, "pendingSettlement"), "kpiFormat": "int",
                       "kpiSub": js_replace(&t("abet_kpi_pending_stake"), "{amount}", &format!("৳{}", ui_str("formatNumber", json!([get(&l, "pendingStake"), 2])))),
                       "kpiIcon": "fa-hourglass-half", "kpiIconTone": "info", "kpiHref": "/admin/bets?status=pending"}),
                json!({"kpiLabel": t("abet_kpi_total"), "kpiValue": get(&l, "total"), "kpiFormat": "int",
                       "kpiSub": if st.is_empty() { Value::Null } else { json!(t("abet_kpi_total_filtered")) },
                       "kpiIcon": "fa-ticket", "kpiIconTone": "success"}),
            ] {
                out += &inc(root, &l, lang, stamp, "kpi-card", kpi);
                out += "\n  ";
            }
            out.truncate(out.len() - 2);
            out += "</section>\n\n";
            out += &inc(root, &l, lang, stamp, "filter-bar", json!({"fbAction": "/admin/bets",
                "fbChips": [chip("", "aui_all"), chip("pending", "aui_status_pending"), chip("won", "aui_status_won"),
                            chip("lost", "aui_status_lost"), chip("void", "aui_status_cancelled")]}));
            out += "\n\n";
            let spec = json!({"dtId": "abet-table", "dtCaption": t("anav_tab_all_bets"),
                "dtSearch": {"placeholder": t("abet_search")}, "dtSticky": true,
                "dtPager": {"page": get(&l, "page"), "total": get(&l, "totalPages"), "base": "/admin/bets",
                            "query": if st.is_empty() { json!({}) } else { json!({"status": st}) }},
                "dtFootHtml": esc_html_q(&json!(js_replace(&t("abet_total_n"), "{n}", &fmt_num(get(&l, "total"), 0)))),
                "dtEmpty": {"icon": "fa-ticket", "title": t("aud_no_bets"), "text": Value::Null}});
            let cols = vec![
                DtCol { typ: "mono", muted: true, sortable: true, ..dtc("id", "#".into()) },
                DtCol { primary: true, cells: Some(bets.iter().map(|b| {
                    let name = if truthy(get(b, "title")) { text(get(b, "title")) }
                        else { t(&format!("bh_tab_{}", text(get(b, "tab")))) };
                    let provider = match get(b, "provider").as_str() {
                        Some("panda_sports") => "Panda Sports".into(), Some("db_live") => "DB Live".into(),
                        Some("db_slots") => "DB Slots".into(), Some("db_esports") => "DB eSports".into(),
                        Some("scorpio") => "Scorpio".into(), _ => or(get(b, "provider"), ""),
                    };
                    let sub = [provider, or(get(b, "detail"), "")].into_iter()
                        .filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
                    format!("<div class=\"u-strong\">{}</div>{}", esc_html_q(&json!(name)),
                        if sub.is_empty() { String::new() } else { format!("<div class=\"u-small u-text-2\">{}</div>", esc_html_q(&json!(sub))) })
                }).collect()), ..dtc("title", t("aud_col_match")) },
                DtCol { cells: Some(bets.iter().map(|b| format!("<a href=\"/admin/users/{}\">{}</a>",
                    num_str(js_num(b.get("user_id"))),
                    esc_html_q(&json!(or(get(b, "username"), &format!("#{}", string_of(b.get("user_id")))))))).collect()),
                    ..dtc("username", t("aui_confirm_user")) },
                DtCol { typ: "money", align: "right", sortable: true, ..dtc("stake", t("aud_col_stake")) },
                DtCol { typ: "money", align: "right", sortable: true, ..dtc("win", t("bh_win")) },
                DtCol { typ: "badge", ..dtc("status", t("aud_col_status")) },
                DtCol { typ: "date", sortable: true, ..dtc("at", t("aud_col_time")) },
            ];
            out += &data_table(root, &l, lang, stamp, &t, &spec, &bets, &cols);
            out += "\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-users" => {
            let users = get(&l, "users").as_array().cloned().unwrap_or_default();
            let search = get(&l, "search").clone();
            let status = get(&l, "status").clone();
            let can_ban = can(&l, "users_ban");
            let total0 = if truthy(get(&l, "total")) { get(&l, "total").clone() } else { json!(0) };
            let mut out = admin_layout(root, &l, lang, stamp, json!({"part": "open",
                "title": t("anav_users"), "active": "users",
                "pageHeader": {"phTitle": t("anav_users"),
                    "phSubtitle": js_replace(&t("auu_total"), "{n}", &fmt_num(&total0, 0))}}));
            out += "\n\n";
            let chip = |v: &str, k: &str| {
                let mut parts: Vec<String> = Vec::new();
                if truthy(&search) { parts.push(format!("search={}", encode_uri(&text(&search)))); }
                if !v.is_empty() { parts.push(format!("status={}", encode_uri(v))); }
                json!({"label": t(k),
                    "href": format!("/admin/users{}", if parts.is_empty() { String::new() } else { format!("?{}", parts.join("&")) }),
                    "active": or(&status, "") == v})
            };
            out += &inc(root, &l, lang, stamp, "filter-bar", json!({"fbAction": "/admin/users",
                "fbHidden": {"status": if truthy(&status) { status.clone() } else { Value::Null }},
                "fbSearch": {"name": "search", "value": or(&search, ""), "placeholder": t("auu_search_placeholder")},
                "fbChips": [chip("", "aui_all"), chip("active", "aui_status_active"), chip("banned", "aui_status_banned"),
                            chip("email_verified", "auu_email_verified"), chip("email_unverified", "auu_email_unverified")]}));
            out += "\n\n";
            let mut query = serde_json::Map::new();
            if truthy(&search) { query.insert("search".into(), search.clone()); }
            if truthy(&status) { query.insert("status".into(), status.clone()); }
            let spec = json!({"dtId": "users-table", "dtCaption": t("anav_users"), "dtSearch": false, "dtSticky": false,
                "dtPager": {"page": get(&l, "page"), "total": get(&l, "totalPages"), "base": "/admin/users", "query": Value::Object(query)},
                "dtFootHtml": esc_html_q(&json!(js_replace(&t("auu_total"), "{n}", &fmt_num(&total0, 0)))),
                "dtEmpty": {"icon": "fa-users", "title": t("auu_no_users"),
                    "text": if truthy(&search) || truthy(&status) { json!(t("auu_try_other_filter")) } else { Value::Null }}});
            let cols = vec![
                DtCol { head_html: if can_ban { Some(format!(
                        "<input type=\"checkbox\" data-users-select-all aria-label=\"{}\">",
                        esc_html_q(&json!(t("auu_select_all"))))) } else { None },
                    cells: Some(users.iter().map(|u| {
                        if truthy(get(u, "is_banned")) || !can_ban { String::new() } else {
                            format!("<input type=\"checkbox\" class=\"user-row-check\" data-id=\"{}\" data-users-check aria-label=\"{}\">",
                                num_str(js_num(u.get("id"))),
                                esc_html_q(&json!(js_replace(&t("apay_select"), "{user}", &text(get(u, "username"))))))
                        }
                    }).collect()), ..dtc("id", t("auu_select")) },
                DtCol { primary: true, sortable: true, cells: Some(users.iter().map(|u| format!(
                        "<div class=\"u-row\"><span class=\"ui-avatar\" aria-hidden=\"true\">{}</span><div class=\"u-grow\"><a class=\"u-strong\" href=\"/admin/users/{}\">{}</a><div class=\"u-small u-text-2\">#{} · {}</div></div></div>",
                        esc_html_q(&json!(initials(get(u, "username")))), num_str(js_num(u.get("id"))),
                        esc_html_q(get(u, "username")), num_str(js_num(u.get("id"))),
                        esc_html_q(&json!(if truthy(get(u, "email")) { text(get(u, "email")) }
                            else if truthy(get(u, "phone")) { text(get(u, "phone")) } else { "—".into() })))).collect()),
                    ..dtc("username", t("aui_confirm_user")) },
                DtCol { typ: "money", align: "right", sortable: true, ..dtc("coins", t("aud_balance")) },
                DtCol { typ: "num", align: "right", sortable: true, muted: true, ..dtc("total_points", t("auu_points")) },
                DtCol { cells: Some(users.iter().map(|u| {
                        let mut s = String::from("<div class=\"u-row u-row--wrap\">");
                        s += &if truthy(get(u, "is_banned")) {
                            status_badge(&json!("banned"), &t("aui_status_banned"))
                        } else { status_badge(&json!("active"), &t("aui_status_active")) };
                        if truthy(get(u, "email")) {
                            s += &if truthy(get(u, "email_verified")) {
                                status_badge(&json!("verified"), &t("auu_email_verified"))
                            } else { status_badge(&json!("pending"), &t("auu_email_unverified")) };
                        }
                        s + "</div>"
                    }).collect()), ..dtc("is_banned", t("aud_col_status")) },
                DtCol { typ: "date", sortable: true, ..dtc("created_at", t("aud_joined")) },
                DtCol { actions: true, typ: "html", cells: Some(users.iter().map(|u| {
                        let id = num_str(js_num(u.get("id")));
                        let mut s = format!("<a class=\"ui-btn ui-btn--secondary ui-btn--sm\" href=\"/admin/users/{id}\"><i class=\"fas fa-eye\" aria-hidden=\"true\"></i><span>{}</span></a>",
                            esc_html_q(&json!(t("auu_view"))));
                        if can_ban {
                            let banned = truthy(get(u, "is_banned"));
                            s += &format!("<form method=\"POST\" action=\"/admin/users/{id}/ban\" data-confirm=\"{}\" data-confirm-user=\"{}\" data-confirm-ok=\"{}\"{}><button type=\"submit\" class=\"ui-btn {} ui-btn--sm\"><i class=\"fas {}\" aria-hidden=\"true\"></i><span>{}</span></button></form>",
                                esc_html_q(&json!(t(if banned { "aud_unban_confirm" } else { "aud_ban_confirm" }))),
                                esc_html_q(get(u, "username")),
                                esc_html_q(&json!(t(if banned { "aud_unban" } else { "aud_ban" }))),
                                if banned { "" } else { " data-confirm-danger" },
                                if banned { "ui-btn--soft-success" } else { "ui-btn--soft-danger" },
                                if banned { "fa-unlock" } else { "fa-ban" },
                                esc_html_q(&json!(t(if banned { "aud_unban" } else { "aud_ban" }))));
                        }
                        format!("<div class=\"u-row u-row--end u-row--wrap\">{s}</div>")
                    }).collect()), ..dtc("actions", t("aui_actions")) },
            ];
            out += &data_table(root, &l, lang, stamp, &t, &spec, &users, &cols);
            out += &format!("\n\n<div class=\"apay-bulk\" id=\"bulkActionBar\" hidden role=\"region\" aria-label=\"{}\">\n  <div class=\"apay-bulk__info\"><strong id=\"bulkSelectedCount\">0</strong> <span>{}</span></div>\n  <div class=\"u-row\">\n    <button type=\"button\" data-users-action=\"clear\" class=\"ui-btn ui-btn--ghost ui-btn--sm\">{}</button>\n    <button type=\"button\" data-users-action=\"bulk-ban\" class=\"ui-btn ui-btn--danger ui-btn--sm\"><i class=\"fas fa-ban\" aria-hidden=\"true\"></i><span>{}</span></button>\n  </div>\n</div>\n<script type=\"application/json\" id=\"users-i18n\">{}</script>\n<script src=\"/js/views/admin-users.js\"></script>\n",
                te("apay_bulk_label"), te("apay_bulk_selected"), te("apay_bulk_clear"), te("auu_ban_selected"),
                json_safe(json!({"confirm_title": t("auu_bulk_ban_title"), "confirm_msg": t("auu_bulk_ban_msg"),
                    "count": t("apay_bulk_count"), "ok": t("auu_ban_selected"), "done": t("apay_bulk_done"),
                    "failed": t("apay_network_error")})));
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "payment-summary" => {
            let days = get(&l, "days").as_array().cloned().unwrap_or_default();
            let totals = get(&l, "totals").clone();
            let range = get(&l, "range").clone();
            let mut out = admin_layout(root, &l, lang, stamp, json!({"part": "open",
                "title": t("anav_tab_daily_summary"), "active": "summary"}));
            out += "\n\n<div class=\"u-grid u-grid--kpi u-mb-5\">\n  ";
            let spark = |k: &str| Value::Array(days.iter().rev().map(|d| get(d, k).clone()).collect());
            for kpi in [
                json!({"kpiLabel": t("afs_total_deposit"), "kpiValue": get(&totals, "depAmount"), "kpiFormat": "money",
                       "kpiSub": js_replace(&t("afs_requests_n"), "{n}", &text(get(&totals, "depCount"))),
                       "kpiIcon": "fa-arrow-down", "kpiIconTone": "success", "kpiSpark": spark("depAmount")}),
                json!({"kpiLabel": t("afs_total_withdraw"), "kpiValue": get(&totals, "wdAmount"), "kpiFormat": "money",
                       "kpiSub": js_replace(&t("afs_requests_n"), "{n}", &text(get(&totals, "wdCount"))),
                       "kpiIcon": "fa-arrow-up", "kpiIconTone": "danger", "kpiSpark": spark("wdAmount")}),
                json!({"kpiLabel": t("afs_net"), "kpiValue": get(&totals, "net"), "kpiFormat": "money",
                       "kpiSub": t("afs_net_sub"), "kpiIcon": "fa-scale-balanced", "kpiSpark": spark("net"), "kpiHero": true}),
                json!({"kpiLabel": t("afs_pending"), "kpiValue": get(&totals, "pending"), "kpiFormat": "int",
                       "kpiSub": t("afs_pending_sub"), "kpiIcon": "fa-hourglass-half", "kpiIconTone": "gold",
                       "kpiHref": if truthy(get(&totals, "pending")) { json!("/payment/admin/payments") } else { Value::Null }}),
            ] {
                out += &inc(root, &l, lang, stamp, "kpi-card", kpi);
                out += "\n  ";
            }
            out.truncate(out.len() - 2);
            out += "</div>\n\n";
            let quick = text(get(&range, "quick"));
            let chip = |k: &str, label: &str| json!({"label": t(label), "href": format!("?quick={k}"), "active": quick == k});
            out += &inc(root, &l, lang, stamp, "filter-bar", json!({"fbAction": "/payment/admin/summary",
                "fbDates": {"fromName": "from", "fromValue": get(&range, "from"), "toName": "to", "toValue": get(&range, "to")},
                "fbChips": [chip("today", "aui_range_today"), chip("7d", "aui_range_7d"),
                            chip("30d", "aui_range_30d"), chip("90d", "aui_range_90d")]}));
            out += "\n\n";
            let spec = json!({"dtId": "psum-table", "dtCaption": t("anav_tab_daily_summary"),
                "dtSearch": false, "dtSticky": true,
                "dtEmpty": {"icon": "fa-calendar-xmark", "title": t("afs_empty_title"), "text": t("afs_empty_text")},
                "dtFootHtml": esc_html_q(&json!(js_replace(&js_replace(&t("afs_range"),
                    "{from}", &text(get(&range, "from"))), "{to}", &text(get(&range, "to")))))});
            let cols = vec![
                DtCol { primary: true, sortable: true, cells: Some(days.iter().map(|r|
                    format!("<time datetime=\"{0}\">{0}</time>", text(get(r, "day")))).collect()),
                    ..dtc("day", t("afs_col_day")) },
                DtCol { typ: "money", dir: Some("in"), align: "right", sortable: true, ..dtc("depAmount", t("afs_col_deposit")) },
                DtCol { typ: "num", align: "right", sortable: true, muted: true, ..dtc("depCount", t("afs_col_dep_count")) },
                DtCol { typ: "money", dir: Some("out"), align: "right", sortable: true, ..dtc("wdAmount", t("afs_col_withdraw")) },
                DtCol { typ: "num", align: "right", sortable: true, muted: true, ..dtc("wdCount", t("afs_col_wd_count")) },
                DtCol { typ: "money", dir: Some("auto"), align: "right", sortable: true, ..dtc("net", t("afs_col_net")) },
                DtCol { typ: "html", align: "right", cells: Some(days.iter().map(|r|
                    if truthy(get(r, "pending")) { status_badge(&json!("pending"), &text(get(r, "pending"))) }
                    else { "<span class=\"u-text-2\">0</span>".into() }).collect()),
                    ..dtc("pending", t("afs_col_pending")) },
            ];
            out += &data_table(root, &l, lang, stamp, &t, &spec, &days, &cols);
            out += "\n\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-game-providers" => {
            let logs = get(&l, "logs").as_array().cloned().unwrap_or_default();
            let providers = get(&l, "providers").as_array().cloned().unwrap_or_default();
            let can_games = can(&l, "games_manage");
            let can_settings = can(&l, "settings_edit");
            let last_log = |name: &Value| logs.iter().find(|x| get(x, "provider") == name).cloned();
            let list: Vec<(Value, String, Option<Value>)> = providers.iter().map(|p| {
                let ll = last_log(get(p, "name"));
                let state = if let Some(s) = p.get("state") { text(s) }
                    else if !truthy(get(p, "enabled")) { "setup".into() }
                    else if ll.as_ref().is_some_and(|x| get(x, "status").as_str() == Some("failed")) { "error".into() }
                    else { "live".into() };
                let ll = if p.get("lastLog").is_some() { Some(get(p, "lastLog").clone()) } else { ll };
                (p.clone(), state, ll)
            }).collect();
            let n_live = list.iter().filter(|(_, s, _)| s == "live").count();
            let n_games: f64 = list.iter().map(|(p, _, _)| { let n = js_num(p.get("live")); if n.is_nan() { 0.0 } else { n } }).sum();
            let n_setup = list.iter().filter(|(_, s, _)| s == "setup").count();
            let n_error = list.iter().filter(|(_, s, _)| s == "error").count();
            let mut out = admin_layout(root, &l, lang, stamp, json!({"part": "open",
                "title": t("anav_providers"), "active": "providers"}));
            out += &format!("\n\n<section class=\"u-grid u-grid--kpi u-mb-5\" aria-label=\"{}\">\n  ", te("adm_prv_summary"));
            for kpi in [
                json!({"kpiLabel": t("adm_prv_kpi_live"), "kpiValue": n_live, "kpiFormat": "int",
                       "kpiSub": js_replace(&t("adm_prv_kpi_of"), "{n}", &list.len().to_string()),
                       "kpiIcon": "fa-plug-circle-check", "kpiIconTone": "success", "kpiHero": true}),
                json!({"kpiLabel": t("adm_prv_kpi_games"), "kpiValue": n_games, "kpiFormat": "int",
                       "kpiSub": t("adm_prv_kpi_games_sub"), "kpiIcon": "fa-gamepad", "kpiIconTone": "info",
                       "kpiHref": if can_games { json!("/admin/games") } else { Value::Null }}),
                json!({"kpiLabel": t("adm_prv_kpi_setup"), "kpiValue": n_setup, "kpiFormat": "int",
                       "kpiIcon": "fa-screwdriver-wrench", "kpiIconTone": "gold",
                       "kpiHref": if can_settings { json!("/admin/games/providers/setup") } else { Value::Null }}),
                json!({"kpiLabel": t("adm_prv_kpi_error"), "kpiValue": n_error, "kpiFormat": "int",
                       "kpiIcon": "fa-triangle-exclamation", "kpiIconTone": "danger"}),
            ] {
                out += &inc(root, &l, lang, stamp, "kpi-card", kpi);
                out += "\n  ";
            }
            out.truncate(out.len() - 2);
            out += "</section>\n\n";
            let csrf = esc(&json!(or(get(&l, "csrfToken"), "")));
            if can_games && n_live > 1 {
                out += &format!("<form method=\"POST\" action=\"/admin/games/sync\" class=\"u-mb-4\" data-ui-busy data-confirm=\"{}\">\n  <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n  <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-rotate\" aria-hidden=\"true\"></i><span>{}</span></button>\n</form>\n",
                    te("anav_qa_sync_games_confirm"), te("adm_prv_sync_all"));
            }
            out += "\n";
            if can_games {
                out += &format!("<form method=\"POST\" action=\"/admin/games/check-popular\" class=\"u-mb-4\" data-ui-busy>\n  <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n  <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-fire\" aria-hidden=\"true\"></i><span>{}</span></button>\n</form>\n",
                    te("adm_prv_check_popular"));
            }
            out += "\n";
            if list.is_empty() {
                out += "<div class=\"ui-card\">";
                out += &inc(root, &l, lang, stamp, "empty-state", json!({"emptyIcon": "fa-plug",
                    "emptyTitle": t("adm_prov_none"), "emptyText": false, "emptyTone": Value::Null}));
                out += "</div>\n";
            }
            out += "<div class=\"aprv-grid\">\n  ";
            for (p, state, ll) in &list {
                let (tone, key, icon) = match state.as_str() {
                    "live" => ("success", "adm_prv_state_live", "fa-circle-check"),
                    "setup" => ("warning", "adm_prv_state_setup", "fa-screwdriver-wrench"),
                    _ => ("danger", "adm_prv_state_error", "fa-triangle-exclamation"),
                };
                let name = get(p, "name");
                out += &format!("  <article class=\"ui-card aprv-card aprv-card--{}\" aria-labelledby=\"aprv-{}\">\n    <header class=\"aprv-card__head\">\n      <span class=\"aprv-logo\" aria-hidden=\"true\">{}</span>\n      <div class=\"u-grow\">\n        <h2 class=\"aprv-card__name\" id=\"aprv-{}\">{}</h2>\n        <span class=\"ui-badge ui-badge--{tone} ui-badge--sm\"><i class=\"fas {icon}\" aria-hidden=\"true\"></i><span>{}</span></span>\n      </div>\n    </header>\n    <dl class=\"aprv-card__stats\">\n      <div><dt>{}</dt><dd class=\"u-num\">{}<span class=\"u-text-2\"> / {}</span></dd></div>\n      <div><dt>{}</dt><dd>{}</dd></div>\n    </dl>\n    ",
                    esc(&json!(state)), esc(name),
                    esc(&json!(initials(&json!(text(name).replace(['-', '_'], " "))))),
                    esc(name), esc(name), te(key), te("adm_prv_games_live"),
                    esc(&json!(fmt_num(get(p, "live"), 0))), esc(&json!(fmt_num(get(p, "total"), 0))),
                    te("adm_prv_last_sync"),
                    if truthy(get(p, "lastSynced")) {
                        format!("<time datetime=\"{}\" data-reltime>{}</time>",
                            esc(&json!(iso_time(get(p, "lastSynced")))),
                            esc(&json!(rel_time(get(p, "lastSynced"), &t))))
                    } else {
                        format!("<span class=\"u-text-2\">{}</span>", te("adm_prv_never"))
                    });
                let problems = get(p, "problems").as_array().cloned().unwrap_or_default();
                if state == "setup" && !problems.is_empty() {
                    out += &format!("    <div class=\"aprv-card__problems\" role=\"note\">\n      <p class=\"u-strong u-danger u-small\">{}</p>\n      <ul>{}</ul>\n    </div>\n    ",
                        te("adm_prv_missing"),
                        problems.iter().map(|x| format!("<li>{}</li>", esc(x))).collect::<String>());
                }
                out += "    ";
                if state == "error" && ll.as_ref().is_some_and(|x| truthy(get(x, "error_message"))) {
                    out += &format!("    <div class=\"aprv-card__problems\" role=\"note\">\n      <p class=\"u-strong u-danger u-small\">{}</p>\n      <p class=\"u-small u-break\">{}</p>\n    </div>\n    ",
                        te("adm_prv_last_error"), esc(get(ll.as_ref().unwrap(), "error_message")));
                }
                out += "    <footer class=\"aprv-card__actions\">\n      ";
                if state == "setup" {
                    out += "        ";
                    if can_settings {
                        out += &format!("<a class=\"ui-btn ui-btn--primary ui-btn--block\" href=\"/admin/games/providers/setup\"><i class=\"fas fa-screwdriver-wrench\" aria-hidden=\"true\"></i><span>{}</span></a>", te("adm_prv_do_setup"));
                    }
                    out += "\n      ";
                } else if can_games {
                    out += &format!("      <form method=\"POST\" action=\"/admin/games/sync\" data-ui-busy>\n        <input type=\"hidden\" name=\"_csrf\" value=\"{csrf}\">\n        <input type=\"hidden\" name=\"provider\" value=\"{}\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\"><i class=\"fas fa-rotate\" aria-hidden=\"true\"></i><span>{}</span></button>\n      </form>\n      ",
                        esc(name), te("adm_prv_sync_now"));
                }
                out += "    </footer>\n  </article>\n  ";
            }
            out += &format!("</div>\n\n<h2 class=\"ui-card__title u-mt-5 u-mb-2\"><i class=\"fas fa-clock-rotate-left\" aria-hidden=\"true\"></i><span>{}</span></h2>\n", te("adm_prv_sync_log"));
            let spec = json!({"dtId": "aprv-logs", "dtCaption": t("adm_prv_sync_log"), "dtSearch": true, "dtSticky": false,
                "dtChips": [{"label": t("aui_status_completed"), "value": "success"}, {"label": t("aui_status_failed"), "value": "failed"}],
                "dtChipKey": "status",
                "dtEmpty": {"icon": "fa-clock-rotate-left", "title": t("adm_prv_no_logs"), "text": Value::Null}});
            let cols = vec![
                DtCol { primary: true, ..dtc("provider", t("adm_prv_col_provider")) },
                DtCol { typ: "badge", ..dtc("status", t("aud_col_status")) },
                DtCol { typ: "num", align: "right", ..dtc("games_added", t("adm_prv_col_added")) },
                DtCol { typ: "num", align: "right", ..dtc("games_updated", t("adm_prv_col_updated")) },
                DtCol { typ: "num", align: "right", ..dtc("games_removed", t("adm_prv_col_removed")) },
                DtCol { cells: Some(logs.iter().map(|x| if truthy(get(x, "error_message")) {
                        format!("<span class=\"u-danger u-small u-break\">{}</span>", esc_html_q(get(x, "error_message")))
                    } else { "<span class=\"u-text-2\">—</span>".into() }).collect()),
                    ..dtc("error_message", t("adm_prv_col_error")) },
                DtCol { typ: "date", sortable: true, ..dtc("started_at", t("aud_col_time")) },
            ];
            out += &data_table(root, &l, lang, stamp, &t, &spec, &logs, &cols);
            out += "\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-user-detail" => {
            let u = get(&l, "u").clone();
            let base = format!("/admin/users/{}", string_of(u.get("id")));
            let cur_tab = or(get(&l, "tab"), "summary");
            let fraud = get(&l, "fraudStatus").clone();
            let risk = or(get(&fraud, "currentRiskLevel"), "none");
            let risk_tone = |r: &str| match r { "high" | "critical" => "danger", "medium" => "warning", "low" => "info", "none" => "success", _ => "neutral" };
            let risk_key = |r: &str| match r { "high" | "critical" => "adash_risk_high", "medium" => "adash_risk_medium", "low" => "adash_risk_low", _ => "aud_risk_none" };
            let stats = if truthy(get(&l, "stats")) { get(&l, "stats").clone() } else { json!({}) };
            let name = if truthy(get(&u, "full_name")) { text(get(&u, "full_name")) } else { text(get(&u, "username")) };
            let banned = truthy(get(&u, "is_banned"));
            let en = get(&l, "lang").as_str() == Some("en");
            let mut out = admin_layout(root, &l, lang, stamp, json!({"part": "open",
                "title": format!("{name} · {}", t("anav_users")), "active": "users"}));
            out += &format!("\n\n<a class=\"ui-btn ui-btn--ghost ui-btn--sm u-mb-4\" href=\"/admin/users\"><i class=\"fas fa-arrow-left\" aria-hidden=\"true\"></i><span>{}</span></a>\n\n\n<section class=\"ui-card aud-profile\" aria-labelledby=\"aud-name\">\n  <div class=\"aud-profile__id\">\n    <span class=\"ui-avatar ui-avatar--lg\" aria-hidden=\"true\">{}</span>\n    <div class=\"u-grow\">\n      <h1 class=\"ui-page-head__title\" id=\"aud-name\">{}</h1>\n      <p class=\"ui-page-head__sub\">@{} · <span class=\"u-mono\">#{}</span></p>\n      <div class=\"u-row u-row--wrap u-mt-2\">\n        {}\n        <span class=\"ui-badge ui-badge--gold\"><i class=\"fas fa-crown\" aria-hidden=\"true\"></i><span>VIP {}</span></span>\n        <span class=\"ui-badge ui-badge--{}\"><i class=\"fas fa-shield-halved\" aria-hidden=\"true\"></i><span>{} · {}</span></span>\n      </div>\n    </div>\n    {}\n  </div>\n  <dl class=\"aud-profile__facts\">\n    <div class=\"aud-balance\"><dt>{}</dt><dd><span class=\"ui-money ui-money--lg\">{}</span></dd></div>\n    <div><dt>{}</dt><dd class=\"u-mono\">{}</dd></div>\n    <div><dt>{}</dt><dd class=\"u-break\">{}{}</dd></div>\n    <div><dt>{}</dt><dd><time datetime=\"{}\">{}</time></dd></div>\n    <div><dt>{}</dt><dd>{}</dd></div>\n  </dl>\n</section>\n\n<div class=\"aud-layout\">\n  <div class=\"aud-main\">\n    <nav class=\"ui-tabs u-mt-5\" aria-label=\"{}\">\n      ",
                te("aud_back_to_users"),
                { let av = text(get(&u, "avatar"));
                  if av.starts_with('/') && !av.starts_with("//") {
                      format!("<img src=\"{}\" alt=\"\">", esc(get(&u, "avatar")))
                  } else { esc(&json!(initials(&json!(name)))) } },
                esc(&json!(name)), esc(get(&u, "username")), esc(get(&u, "id")),
                if banned {
                    format!("<span class=\"ui-badge ui-badge--danger\"><i class=\"fas fa-ban\" aria-hidden=\"true\"></i><span>{}</span></span>", te("aui_status_banned"))
                } else {
                    format!("<span class=\"ui-badge ui-badge--success\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>{}</span></span>", te("aui_status_active"))
                },
                esc(&json!(or(get(&u, "vip_level"), "0"))), risk_tone(&risk), te("aud_risk"), te(risk_key(&risk)),
                if can(&l, "users_edit") {
                    format!("<button type=\"button\" class=\"ui-btn ui-btn--secondary ui-btn--sm\" data-ui-modal-open=\"aud-edit\"><i class=\"fas fa-pen\" aria-hidden=\"true\"></i><span>{}</span></button>", te("adm_edit_action"))
                } else { String::new() },
                te("aud_balance"), esc(&json!(fmt_money(get(&u, "coins")))),
                te("aud_phone"), esc(&json!(or(get(&u, "phone"), "—"))),
                te("aud_email"), esc(&json!(or(get(&u, "email"), "—"))),
                if truthy(get(&u, "email")) && truthy(get(&u, "email_verified")) {
                    format!(" <i class=\"fas fa-circle-check u-success\" aria-label=\"{}\"></i>", te("aui_status_verified"))
                } else { String::new() },
                te("aud_joined"), esc(&json!(iso_time(get(&u, "created_at")))),
                esc(&json!(if truthy(get(&u, "created_at")) { joined_day(u.get("created_at"), en) } else { "—".into() })),
                te("aud_last_login"),
                if truthy(get(&u, "last_login")) {
                    format!("<time datetime=\"{}\" data-reltime>{}</time>",
                        esc(&json!(iso_time(get(&u, "last_login")))),
                        esc(&json!(rel_time(get(&u, "last_login"), &t))))
                } else { "—".into() },
                te("aud_tabs_label"));
            for (id, icon, key) in [("summary", "fa-gauge", "aud_tab_summary"), ("transactions", "fa-receipt", "aud_tab_transactions"),
                                    ("bets", "fa-ticket", "aud_tab_bets"), ("bonuses", "fa-gift", "aud_tab_bonuses"),
                                    ("devices", "fa-laptop", "aud_tab_devices"), ("notes", "fa-note-sticky", "aud_tab_notes")] {
                let on = id == cur_tab;
                out += &format!("      <a class=\"ui-tab{}\" href=\"{base}?tab={id}\"{}><i class=\"fas {icon}\" aria-hidden=\"true\"></i><span>{}</span></a>\n      ",
                    if on { " is-active" } else { "" }, if on { " aria-current=\"page\"" } else { "" }, te(key));
            }
            out += "    </nav>\n\n    ";
            if cur_tab == "summary" {
                out += "    <div class=\"u-grid u-grid--kpi u-mb-5\">\n      ";
                for kpi in [
                    json!({"kpiLabel": t("aud_total_deposit"), "kpiValue": get(&stats, "totalDeposit"), "kpiFormat": "money", "kpiIcon": "fa-arrow-down", "kpiIconTone": "success"}),
                    json!({"kpiLabel": t("aud_total_withdraw"), "kpiValue": get(&stats, "totalWithdraw"), "kpiFormat": "money", "kpiIcon": "fa-arrow-up", "kpiIconTone": "danger"}),
                    json!({"kpiLabel": t("aud_total_bet"), "kpiValue": get(&stats, "totalBet"), "kpiFormat": "money",
                           "kpiSub": js_replace(&t("aud_bet_count"), "{n}", &fmt_num(&json!(if truthy(get(&stats, "betCount")) { get(&stats, "betCount").clone() } else { json!(0) }), 0)),
                           "kpiIcon": "fa-ticket", "kpiIconTone": "info"}),
                    json!({"kpiLabel": t("aud_referrals"), "kpiValue": if truthy(get(&l, "referralCount")) { get(&l, "referralCount").clone() } else { json!(0) },
                           "kpiFormat": "int", "kpiIcon": "fa-user-group", "kpiIconTone": "gold"}),
                ] {
                    out += &inc(root, &l, lang, stamp, "kpi-card", kpi);
                    out += "\n      ";
                }
                out.truncate(out.len() - 2);
                out += "</div>\n\n    <div class=\"u-grid u-grid--2\">\n      <section class=\"ui-card\">\n        <div class=\"ui-card__head\"><h2 class=\"ui-card__title\"><i class=\"fas fa-triangle-exclamation\" aria-hidden=\"true\"></i><span>";
                out += &te("aud_fraud_flags");
                out += "</span></h2></div>\n        <div class=\"ui-card__body\">\n          ";
                let flags = get(&fraud, "flags").as_array().cloned().unwrap_or_default();
                if flags.is_empty() {
                    out += "          ";
                    out += &inc(root, &l, lang, stamp, "empty-state", json!({"emptyIcon": "fa-shield-halved",
                        "emptyTitle": t("aud_no_flags"), "emptyText": false, "emptyTone": "success"}));
                    out += "\n          ";
                } else {
                    out += "          <ul class=\"ui-list\">\n            ";
                    for fl in &flags {
                        out += &format!("            <li class=\"ui-list__item\">\n              <div class=\"ui-list__main\"><div class=\"ui-list__title\">{}</div><div class=\"ui-list__meta\"><time datetime=\"{}\" data-reltime>{}</time> · {}</div></div>\n              <span class=\"ui-badge ui-badge--{} ui-badge--sm\"><span class=\"ui-badge__dot\" aria-hidden=\"true\"></span><span>{}</span></span>\n              ",
                            esc(&json!(or(get(fl, "reason"), "—"))),
                            esc(&json!(iso_time(get(fl, "created_at")))),
                            esc(&json!(rel_time(get(fl, "created_at"), &t))),
                            esc(&json!(status_label(get(fl, "status"), &t))),
                            risk_tone(&text(get(fl, "risk_level"))), te(risk_key(&text(get(fl, "risk_level")))));
                        if get(fl, "status").as_str() == Some("open") && can(&l, "bot_monitoring_manage") {
                            out += &format!("              <form method=\"POST\" action=\"/admin/fraud-logs/{}/review\"><input type=\"hidden\" name=\"action\" value=\"reviewed\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-success ui-btn--sm\">{}</button></form>\n              <form method=\"POST\" action=\"/admin/fraud-logs/{}/review\"><input type=\"hidden\" name=\"action\" value=\"dismiss\"><button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--sm\">{}</button></form>\n              ",
                                esc(get(fl, "id")), te("aud_mark_reviewed"), esc(get(fl, "id")), te("aud_dismiss"));
                        }
                        out += "            </li>\n            ";
                    }
                    out += "          </ul>\n          ";
                }
                let pin = get(&l, "pinStatus").clone();
                let same_ip = get(&l, "sameIp").as_array().cloned().unwrap_or_default();
                out += &format!("        </div>\n      </section>\n      <section class=\"ui-card\">\n        <div class=\"ui-card__head\"><h2 class=\"ui-card__title\"><i class=\"fas fa-lock\" aria-hidden=\"true\"></i><span>{}</span></h2></div>\n        <div class=\"ui-card__body\">\n          <dl class=\"ui-kv\">\n            <div class=\"ui-kv__item\"><dt>{}</dt><dd>{}</dd></div>\n            <div class=\"ui-kv__item\"><dt>{}</dt><dd class=\"u-mono\">{}</dd></div>\n            <div class=\"ui-kv__item\"><dt>{}</dt><dd>\n              {}\n            </dd></div>\n          </dl>\n        </div>\n      </section>\n    </div>\n    ",
                    te("aud_security"), te("aud_withdraw_pin"),
                    if truthy(&pin) && truthy(get(&pin, "configured")) {
                        if truthy(get(&pin, "locked")) { status_badge(&json!("blocked"), &t("aud_pin_locked")) }
                        else { status_badge(&json!("active"), &t("aud_pin_set")) }
                    } else { status_badge(&json!("inactive"), &t("aud_pin_not_set")) },
                    te("aud_last_ip"), esc(&json!(or(get(&u, "last_ip"), "—"))),
                    te("aud_same_ip"),
                    if same_ip.is_empty() {
                        format!("<span class=\"u-text-2\">{}</span>", te("aud_none"))
                    } else {
                        same_ip.iter().enumerate().map(|(i, s)| format!("<a href=\"/admin/users/{}\">@{}</a>{}",
                            esc(get(s, "id")), esc(get(s, "username")),
                            if i + 1 < same_ip.len() { ", " } else { "" })).collect::<String>()
                    });
            }
            out += "\n    ";
            if cur_tab == "transactions" {
                let payments = get(&l, "payments").as_array().cloned().unwrap_or_default();
                let txns = get(&l, "transactions").as_array().cloned().unwrap_or_default();
                out += &format!("    <h2 class=\"ui-card__title u-mb-2\"><i class=\"fas fa-money-bill-transfer\" aria-hidden=\"true\"></i><span>{}</span></h2>\n    ", te("aud_payment_requests"));
                let spec = json!({"dtId": "aud-payments", "dtCaption": t("aud_payment_requests"), "dtSearch": true, "dtSticky": false,
                    "dtEmpty": {"icon": "fa-receipt", "title": t("aud_no_payments"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, cells: Some(payments.iter().map(|p| format!("{} <span class=\"u-text-2 u-small\">{}</span>",
                        esc_html_q(&json!(t(if get(p, "type").as_str() == Some("withdraw") { "adash_type_withdraw" } else { "adash_type_deposit" }))),
                        esc_html_q(&json!(or(get(p, "method"), "").to_uppercase())))).collect()),
                        ..dtc("type", t("aud_col_type")) },
                    DtCol { typ: "html", align: "right", sortable: true, cells: Some(payments.iter().map(|p|
                        money_html(get(p, "amount"), Some(if get(p, "type").as_str() == Some("withdraw") { "out" } else { "in" }))).collect()),
                        ..dtc("amount", t("aud_col_amount")) },
                    DtCol { typ: "trx", ..dtc("transaction_id", "TrxID".into()) },
                    DtCol { typ: "badge", ..dtc("status", t("aud_col_status")) },
                    DtCol { typ: "date", sortable: true, ..dtc("created_at", t("aud_col_time")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &payments, &cols);
                out += &format!("\n    <h2 class=\"ui-card__title u-mt-5 u-mb-2\"><i class=\"fas fa-coins\" aria-hidden=\"true\"></i><span>{}</span></h2>\n    ", te("aud_coin_history"));
                let spec = json!({"dtId": "aud-coins", "dtCaption": t("aud_coin_history"), "dtSearch": true, "dtSticky": false,
                    "dtEmpty": {"icon": "fa-coins", "title": t("aud_no_coin_tx"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, cells: Some(txns.iter().map(|x| esc_html_q(&json!(
                        if truthy(get(x, "description")) { text(get(x, "description")) }
                        else if truthy(get(x, "type")) { text(get(x, "type")) } else { "—".into() }))).collect()),
                        ..dtc("description", t("aud_col_desc")) },
                    DtCol { muted: true, ..dtc("type", t("aud_col_type")) },
                    DtCol { typ: "money", dir: Some("auto"), align: "right", sortable: true, ..dtc("amount", t("aud_col_amount")) },
                    DtCol { typ: "date", sortable: true, ..dtc("created_at", t("aud_col_time")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &txns, &cols);
                out += "\n    ";
            }
            out += "\n    ";
            if cur_tab == "bets" {
                let bets = get(&l, "bets").as_array().cloned().unwrap_or_default();
                out += "    ";
                let spec = json!({"dtId": "aud-bets", "dtCaption": t("aud_tab_bets"), "dtSearch": true, "dtSticky": false,
                    "dtChips": [{"label": t("aui_status_won"), "value": "won"}, {"label": t("aui_status_lost"), "value": "lost"},
                                {"label": t("aui_status_pending"), "value": "pending"}],
                    "dtChipKey": "status",
                    "dtEmpty": {"icon": "fa-ticket", "title": t("aud_no_bets"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, cells: Some(bets.iter().map(|b| format!("<div class=\"u-strong\">{}</div>{}",
                        esc_html_q(&json!(if truthy(get(b, "title")) { text(get(b, "title")) }
                            else { t(&format!("bh_tab_{}", text(get(b, "tab")))) })),
                        if truthy(get(b, "detail")) {
                            format!("<div class=\"u-small u-text-2\">{}</div>", esc_html_q(get(b, "detail")))
                        } else { String::new() })).collect()),
                        ..dtc("title", t("aud_col_match")) },
                    DtCol { typ: "money", dir: Some("out"), align: "right", sortable: true, ..dtc("stake", t("aud_col_stake")) },
                    DtCol { typ: "money", align: "right", sortable: true, ..dtc("win", t("bh_win")) },
                    DtCol { typ: "badge", ..dtc("status", t("aud_col_status")) },
                    DtCol { typ: "date", sortable: true, ..dtc("at", t("aud_col_time")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &bets, &cols);
                out += "\n    ";
            }
            out += "\n    ";
            if cur_tab == "bonuses" {
                let bonuses = get(&l, "bonuses").as_array().cloned().unwrap_or_default();
                let free = get(&l, "freeBets").as_array().cloned().unwrap_or_default();
                out += "    ";
                let spec = json!({"dtId": "aud-bonuses", "dtCaption": t("aud_tab_bonuses"), "dtSearch": false, "dtSticky": false,
                    "dtEmpty": {"icon": "fa-gift", "title": t("aud_no_bonuses"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, ..dtc("bonus_type", t("aud_col_bonus_type")) },
                    DtCol { typ: "money", dir: Some("in"), align: "right", sortable: true, ..dtc("bonus_amount", t("aud_col_amount")) },
                    DtCol { cells: Some(bonuses.iter().map(|b| {
                        let num = |k: &str| { let n = js_num(b.get(k)); if n.is_nan() { 0.0 } else { n } };
                        let req = num("sports_required") + num("casino_required");
                        let done = num("sports_done") + num("casino_done");
                        if req != 0.0 {
                            format!("<span class=\"u-num\">{} / {}</span>",
                                esc_html_q(&json!(fmt_money(&json!(done)))),
                                esc_html_q(&json!(fmt_money(&json!(req)))))
                        } else { "—".into() }
                    }).collect()), ..dtc("sports_done", t("aud_col_turnover")) },
                    DtCol { typ: "badge", ..dtc("status", t("aud_col_status")) },
                    DtCol { typ: "date", sortable: true, ..dtc("created_at", t("aud_col_time")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &bonuses, &cols);
                out += &format!("\n    <h2 class=\"ui-card__title u-mt-5 u-mb-2\"><i class=\"fas fa-ticket-simple\" aria-hidden=\"true\"></i><span>{}</span></h2>\n    ", te("aud_free_bets"));
                let spec = json!({"dtId": "aud-freebets", "dtCaption": t("aud_free_bets"), "dtSearch": false, "dtSticky": false,
                    "dtEmpty": {"icon": "fa-ticket-simple", "title": t("aud_no_freebets"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, cells: Some(free.iter().map(|f|
                        esc_html_q(&json!(or(get(f, "reason"), "—")))).collect()),
                        ..dtc("reason", t("aud_col_reason")) },
                    DtCol { typ: "money", dir: Some("in"), align: "right", ..dtc("amount", t("aud_col_amount")) },
                    DtCol { typ: "badge", ..dtc("status", t("aud_col_status")) },
                    DtCol { typ: "date", sortable: true, ..dtc("created_at", t("aud_col_time")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &free, &cols);
                out += "\n    ";
            }
            out += "\n    ";
            if cur_tab == "devices" {
                let dev = get(&l, "deviceOverview").clone();
                let sessions = get(&dev, "activeSessions").as_array().cloned().unwrap_or_default();
                let logins = get(&dev, "recentLogins").as_array().cloned().unwrap_or_default();
                out += &format!("    <h2 class=\"ui-card__title u-mb-2\"><i class=\"fas fa-desktop\" aria-hidden=\"true\"></i><span>{}</span></h2>\n    ", te("aud_active_sessions"));
                let spec = json!({"dtId": "aud-sessions", "dtCaption": t("aud_active_sessions"), "dtSearch": false, "dtSticky": false,
                    "dtEmpty": {"icon": "fa-desktop", "title": t("aud_no_sessions"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, cells: Some(sessions.iter().map(|d| format!("{}{}",
                        esc_html_q(&json!(or(get(d, "device_name"), "—"))),
                        if truthy(get(d, "is_new_device")) {
                            format!(" {}", status_badge(&json!("new"), &t("aud_new_device")))
                        } else { String::new() })).collect()),
                        ..dtc("device_name", t("aud_col_device")) },
                    DtCol { typ: "mono", ..dtc("ip", "IP".into()) },
                    DtCol { typ: "date", sortable: true, ..dtc("last_activity", t("aud_col_last_activity")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &sessions, &cols);
                out += &format!("\n    <h2 class=\"ui-card__title u-mt-5 u-mb-2\"><i class=\"fas fa-right-to-bracket\" aria-hidden=\"true\"></i><span>{}</span></h2>\n    ", te("aud_login_history"));
                let spec = json!({"dtId": "aud-logins", "dtCaption": t("aud_login_history"), "dtSearch": true, "dtSticky": false,
                    "dtEmpty": {"icon": "fa-right-to-bracket", "title": t("aud_no_logins"), "text": Value::Null}});
                let cols = vec![
                    DtCol { primary: true, cells: Some(logins.iter().map(|x| {
                        let label = [get(x, "browser"), get(x, "os")].into_iter()
                            .filter(|v| truthy(v)).map(|v| text(v)).collect::<Vec<_>>().join(" · ");
                        format!("{}{}", esc_html_q(&json!(if label.is_empty() { "—".into() } else { label })),
                            if truthy(get(x, "is_new_device")) {
                                format!(" {}", status_badge(&json!("new"), &t("aud_new_device")))
                            } else { String::new() })
                    }).collect()), ..dtc("browser", t("aud_col_device")) },
                    DtCol { typ: "mono", ..dtc("ip", "IP".into()) },
                    DtCol { typ: "date", sortable: true, ..dtc("created_at", t("aud_col_time")) },
                ];
                out += &data_table(root, &l, lang, stamp, &t, &spec, &logins, &cols);
                out += "\n    ";
            }
            out += "\n    ";
            if cur_tab == "notes" {
                out += &format!("    <section class=\"ui-card ui-card--pad\">\n      <form method=\"POST\" action=\"{base}/note\" class=\"u-stack\">\n        ");
                out += &inc(root, &l, lang, stamp, "form-field", json!({"ffName": "note", "ffLabel": t("aud_note_label"),
                    "ffType": "textarea", "ffRows": 8, "ffValue": or(get(&u, "admin_note"), ""),
                    "ffPlaceholder": t("aud_note_ph"), "ffHelp": t("aud_note_help"),
                    "ffDisabled": !can(&l, "users_edit"), "ffAttrs": {"maxlength": 2000}}));
                out += "\n        ";
                if can(&l, "users_edit") {
                    out += &format!("<div class=\"ui-form-actions\"><button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-floppy-disk\" aria-hidden=\"true\"></i><span>{}</span></button></div>", te("aud_note_save"));
                }
                out += "\n      </form>\n    </section>\n    ";
            }
            out += &format!("  </div>\n\n  \n  <aside class=\"aud-side\" aria-label=\"{}\">\n    <section class=\"ui-card\">\n      <div class=\"ui-card__head\"><h2 class=\"ui-card__title\"><i class=\"fas fa-bolt\" aria-hidden=\"true\"></i><span>{}</span></h2></div>\n      <div class=\"ui-card__body u-stack u-stack--sm\">\n        ",
                te("aud_quick_actions"), te("aud_quick_actions"));
            if can(&l, "users_edit") {
                out += &format!("        <button type=\"button\" class=\"ui-btn ui-btn--secondary ui-btn--block\" data-ui-modal-open=\"aud-balance\"><i class=\"fas fa-scale-balanced\" aria-hidden=\"true\"></i><span>{}</span></button>\n        <button type=\"button\" class=\"ui-btn ui-btn--secondary ui-btn--block\" data-ui-modal-open=\"aud-freebet\"><i class=\"fas fa-gift\" aria-hidden=\"true\"></i><span>{}</span></button>\n        ",
                    te("aud_adjust_balance"), te("aud_free_bet"));
            }
            out += "        ";
            if can(&l, "settings_edit") {
                out += &format!("<button type=\"button\" class=\"ui-btn ui-btn--secondary ui-btn--block\" data-ui-modal-open=\"aud-notify\"><i class=\"fas fa-paper-plane\" aria-hidden=\"true\"></i><span>{}</span></button>", te("aud_send_notification"));
            }
            out += "\n        ";
            if can(&l, "users_view") {
                out += &format!("<a class=\"ui-btn ui-btn--secondary ui-btn--block\" href=\"/admin/password-resets\"><i class=\"fas fa-key\" aria-hidden=\"true\"></i><span>{}</span></a>", te("aud_password_reset"));
            }
            out += "\n        ";
            if can(&l, "security_reset") {
                let hold = get(&l, "resetHold").clone();
                out += "        ";
                if truthy(&hold) && truthy(get(&hold, "blocked")) {
                    let mins = js_num(hold.get("minutesLeft"));
                    out += &format!("        <form method=\"POST\" action=\"{base}/clear-reset-hold\" data-confirm=\"{}\" data-confirm-user=\"{}\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\"><i class=\"fas fa-hourglass-half\" aria-hidden=\"true\"></i><span>{}</span></button>\n        </form>\n        ",
                        te("aud_hold_confirm"), esc(get(&u, "username")),
                        esc(&json!(js_replace(&js_replace(&t("aud_hold_clear"),
                            "{hours}", &num_str((mins / 60.0).floor())),
                            "{minutes}", &num_str(mins % 60.0)))));
                }
                out += &format!("        <form method=\"POST\" action=\"{base}/withdraw-pin/reset\" data-confirm=\"{}\" data-confirm-user=\"{}\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--secondary ui-btn--block\"><i class=\"fas fa-unlock-keyhole\" aria-hidden=\"true\"></i><span>{}</span></button>\n        </form>\n        ",
                    te("aud_pin_reset_confirm"), esc(get(&u, "username")), te("aud_pin_reset"));
            }
            out += "        ";
            if can(&l, "users_ban") {
                let coins = js_num(u.get("coins"));
                out += &format!("        <form method=\"POST\" action=\"{base}/ban\" data-confirm=\"{}\" data-confirm-title=\"{}\" data-confirm-user=\"{}\" data-confirm-amount=\"{}\"{} data-confirm-ok=\"{}\">\n          <button type=\"submit\" class=\"ui-btn {} ui-btn--block\"><i class=\"fas {}\" aria-hidden=\"true\"></i><span>{}</span></button>\n        </form>\n        ",
                    te(if banned { "aud_unban_confirm" } else { "aud_ban_confirm" }),
                    te(if banned { "aud_unban" } else { "aud_ban" }), esc(get(&u, "username")),
                    esc(&json!(num_str(if coins.is_nan() || coins == 0.0 { 0.0 } else { coins }))),
                    if banned { "" } else { " data-confirm-danger" },
                    te(if banned { "aud_unban" } else { "aud_ban" }),
                    if banned { "ui-btn--soft-success" } else { "ui-btn--soft-danger" },
                    if banned { "fa-unlock" } else { "fa-ban" },
                    te(if banned { "aud_unban" } else { "aud_ban" }));
            }
            out += "        ";
            if can(&l, "users_delete") {
                let coins = js_num(u.get("coins"));
                out += &format!("        <form method=\"POST\" action=\"{base}/delete\" data-confirm=\"{}\" data-confirm-title=\"{}\" data-confirm-user=\"{}\" data-confirm-amount=\"{}\" data-confirm-danger data-confirm-ok=\"{}\">\n          <button type=\"submit\" class=\"ui-btn ui-btn--ghost ui-btn--block u-danger\"><i class=\"fas fa-trash\" aria-hidden=\"true\"></i><span>{}</span></button>\n        </form>\n        ",
                    te("aud_delete_confirm"), te("aud_delete_user"), esc(get(&u, "username")),
                    esc(&json!(num_str(if coins.is_nan() || coins == 0.0 { 0.0 } else { coins }))),
                    te("aud_delete_user"), te("aud_delete_user"));
            }
            out += "      </div>\n    </section>\n  </aside>\n</div>\n\n\n";
            let eh = |s: String| esc_html_q(&json!(s));
            let amount_form = |action: &str, confirm: &str, dir: &str, danger: bool, title: &str,
                               btn_cls: &str, icon: &str, label: &str, extra_cls: &str| {
                format!("<form method=\"POST\" action=\"{base}{action}\" class=\"u-stack u-stack--sm{extra_cls}\" data-aud-balance data-confirm=\"{}\" data-confirm-user=\"{}\" data-confirm-amount-dir=\"{dir}\"{}>{}<div class=\"aud-inline\"><input class=\"ui-input\" type=\"number\" name=\"amount\" min=\"1\" step=\"1\" required placeholder=\"{}\" aria-label=\"{}\"><input class=\"ui-input u-mono\" type=\"text\" name=\"twofa_code\" inputmode=\"numeric\" autocomplete=\"one-time-code\" maxlength=\"11\" required placeholder=\"{}\" aria-label=\"2FA\"></div><button type=\"submit\" class=\"ui-btn {btn_cls} ui-btn--block\"><i class=\"fas {icon}\" aria-hidden=\"true\"></i><span>{}</span></button></form>",
                    eh(t(confirm)), eh(text(get(&u, "username"))),
                    if danger { " data-confirm-danger" } else { "" },
                    if title.is_empty() { String::new() } else { format!("<p class=\"ui-label\">{}</p>", eh(t(title))) },
                    eh(t("aud_col_amount")), eh(t("aud_col_amount")),
                    eh(t("admin_2fa_stepup_placeholder")), eh(t(label)))
            };
            if can(&l, "users_edit") {
                let body = amount_form("/coins/add", "aud_add_confirm", "in", false, "aud_add_title",
                        "ui-btn--success", "fa-plus", "aud_add", "")
                    + &amount_form("/coins/remove", "aud_remove_confirm", "out", true, "aud_remove_title",
                        "ui-btn--danger", "fa-minus", "aud_subtract", " u-mt-5");
                out += &inc(root, &l, lang, stamp, "modal", json!({"modalId": "aud-balance",
                    "modalTitle": t("aud_adjust_balance"),
                    "modalText": js_replace(&t("aud_adjust_balance_sub"), "{v}", &fmt_money(get(&u, "coins"))),
                    "modalIcon": "fa-scale-balanced", "modalBody": body}));
                out += "\n\n";
                let body = amount_form("/freebet", "aud_freebet_confirm", "in", false, "",
                    "ui-btn--primary", "fa-gift", "aud_free_bet", "");
                out += &inc(root, &l, lang, stamp, "modal", json!({"modalId": "aud-freebet",
                    "modalTitle": t("aud_free_bet"), "modalIcon": "fa-gift", "modalBody": body}));
                out += "\n\n";
                let ff = |extra: Value| inc(root, &l, lang, stamp, "form-field", extra);
                let body = format!("<form method=\"POST\" action=\"{base}/edit-profile\" class=\"u-stack\">{}{}{}<div class=\"ui-form-actions\"><button type=\"button\" class=\"ui-btn ui-btn--secondary\" data-ui-modal-close>{}</button><button type=\"submit\" class=\"ui-btn ui-btn--primary\">{}</button></div></form>",
                    ff(json!({"ffName": "username", "ffLabel": t("aud_username"), "ffType": "text",
                        "ffValue": get(&u, "username"), "ffRequired": true, "ffAttrs": {"maxlength": 50}})),
                    ff(json!({"ffName": "email", "ffLabel": t("aud_email"), "ffType": "email",
                        "ffValue": or(get(&u, "email"), "")})),
                    ff(json!({"ffName": "phone", "ffLabel": t("aud_phone"), "ffType": "tel",
                        "ffValue": or(get(&u, "phone"), ""), "ffPlaceholder": "01XXXXXXXXX"})),
                    eh(t("aui_js_cancel")), eh(t("aud_save")));
                out += &inc(root, &l, lang, stamp, "modal", json!({"modalId": "aud-edit",
                    "modalTitle": t("aud_edit_profile"), "modalIcon": "fa-pen", "modalBody": body}));
                out += "\n";
            }
            out += "\n";
            if can(&l, "settings_edit") {
                let ff = |extra: Value| inc(root, &l, lang, stamp, "form-field", extra);
                let body = format!("<form method=\"POST\" action=\"{base}/notify\" class=\"u-stack\">{}{}<div class=\"ui-form-actions\"><button type=\"button\" class=\"ui-btn ui-btn--secondary\" data-ui-modal-close>{}</button><button type=\"submit\" class=\"ui-btn ui-btn--primary\"><i class=\"fas fa-paper-plane\" aria-hidden=\"true\"></i><span>{}</span></button></div></form>",
                    ff(json!({"ffName": "title", "ffLabel": t("aud_notify_title"), "ffType": "text", "ffValue": "",
                        "ffRequired": true, "ffId": "aud-n-title", "ffAttrs": {"maxlength": 150}})),
                    ff(json!({"ffName": "message", "ffLabel": t("aud_notify_message"), "ffType": "textarea", "ffValue": "",
                        "ffRequired": true, "ffId": "aud-n-msg", "ffAttrs": {"maxlength": 500}, "ffRows": 4})),
                    eh(t("aui_js_cancel")), eh(t("aud_send")));
                out += &inc(root, &l, lang, stamp, "modal", json!({"modalId": "aud-notify",
                    "modalTitle": t("aud_send_notification"),
                    "modalText": js_replace(&t("aud_notify_sub"), "{user}", &text(get(&u, "username"))),
                    "modalIcon": "fa-paper-plane", "modalBody": body}));
                out += "\n";
            }
            out += "\n<script src=\"/js/views/admin-user-detail.js\"></script>\n";
            out += &admin_layout(root, &l, lang, stamp, json!({"part": "close", "__resolved": get(&l, "__resolvedClose")}));
            out + "\n"
        }
        "admin-login-history" => {
            let logs = get(&l, "logs").as_array().cloned().unwrap_or_default();
            let f = if truthy(get(&l, "filters")) { get(&l, "filters").clone() } else { json!({}) };
            let mut rows = String::new();
            for x in &logs {
                let user_label = if truthy(get(x, "username")) {
                    format!("{} <span class=\"u-text-2\">(#{})</span>", esc_html_q(get(x, "username")), text(get(x, "user_id")))
                } else { format!("#{}", or(get(x, "user_id"), "-")) };
                let device = {
                    let label = [get(x, "browser"), get(x, "os")].into_iter()
                        .filter(|v| truthy(v)).map(|v| text(v)).collect::<Vec<_>>().join(" · ");
                    let label = if label.is_empty() { "Unknown".into() } else { label };
                    format!("{}{}", esc_html_q(&json!(label)),
                        if truthy(get(x, "deviceType")) && get(x, "deviceType").as_str() != Some("Desktop") {
                            format!(" <span class=\"u-text-2\">({})</span>", esc_html_q(get(x, "deviceType")))
                        } else { String::new() })
                };
                rows += &format!("<tr class=\"align-top\"><td class=\"\"><a href=\"/admin/users/{}\" class=\"font-semibold u-brand hover:underline\">{user_label}</a></td><td class=\"\">{device}</td><td class=\"font-mono is-muted u-mono\">{}</td><td class=\"is-muted\">{}</td><td class=\"\">{}</td><td class=\"is-muted\">{}</td></tr>",
                    or(get(x, "user_id"), ""), esc_html_q(get(x, "ip")),
                    esc_html_q(&json!(or(get(x, "location"), &t("alh_unknown")))),
                    if truthy(get(x, "is_new_device")) {
                        format!("<span class=\"ui-badge ui-badge--warning\">{}</span>", t("alh_new_device"))
                    } else { "<span class=\"text-xs u-text-2\">-</span>".into() },
                    us_date(x.get("created_at"), false));
            }
            if rows.is_empty() {
                rows = format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("alh_no_records"));
            }
            let qs = ["q", "new_device", "from", "to"].iter()
                .map(|k| format!("{k}={}", encode_uri(&or(get(&f, k), ""))))
                .collect::<Vec<_>>().join("&");
            let page = js_num(l.get("page"));
            let total_pages = js_num(l.get("totalPages"));
            let body = format!("\n<div class=\"max-w-7xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">{}</p>\n        </div>\n    </div>\n\n    <form method=\"GET\" action=\"/admin/login-history\" class=\"flex flex-wrap gap-3 mb-6\">\n        <input type=\"text\" name=\"q\" value=\"{}\" placeholder=\"{}\"\n               class=\"ui-input flex-1 min-w-[220px]\">\n        <select name=\"new_device\" class=\"ui-select\">\n            <option value=\"\">{}</option>\n            <option value=\"1\" {}>{}</option>\n        </select>\n        <input type=\"date\" name=\"from\" value=\"{}\" class=\"ui-input\">\n        <input type=\"date\" name=\"to\" value=\"{}\" class=\"ui-input\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">{}</button>\n        {}\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">IP</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">{rows}</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3 mt-6\">\n        {}\n        <span class=\"px-4 py-2 text-sm u-text-2\">{}</span>\n        {}\n    </div>\n</div>\n",
                js_replace(&t("alh_subtitle"), "{n}", &or(get(&l, "total"), "0")),
                esc_html_q(&json!(or(get(&f, "q"), ""))), t("alh_search"), t("alh_all_logins"),
                if get(&f, "new_device").as_str() == Some("1") { "selected" } else { "" }, t("alh_new_only"),
                esc_html_q(&json!(or(get(&f, "from"), ""))), esc_html_q(&json!(or(get(&f, "to"), ""))),
                t("ash_filter"),
                if truthy(get(&f, "q")) || truthy(get(&f, "new_device")) || truthy(get(&f, "from")) || truthy(get(&f, "to")) {
                    format!("<a href=\"/admin/login-history\" class=\"ui-btn ui-btn--secondary\">{}</a>", t("ash_reset"))
                } else { String::new() },
                t("ap5_user"), t("ap5_device_browser"), t("ap5_location"), t("ap5_status"), t("ap5_date"),
                if page > 1.0 {
                    format!("<a href=\"/admin/login-history?page={}&{qs}\" class=\"ui-btn ui-btn--secondary\">← {}</a>",
                        num_str(page - 1.0), t("ash_prev_page"))
                } else { String::new() },
                js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &string_of(l.get("page"))),
                    "{pages}", &string_of(l.get("totalPages"))),
                if page < total_pages {
                    format!("<a href=\"/admin/login-history?page={}&{qs}\" class=\"ui-btn ui-btn--secondary\">{} →</a>",
                        num_str(page + 1.0), t("ash_next_page"))
                } else { String::new() });
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "login-history",
                "title": t("ap5_login_history"), "active": "login-history", "body": body}));
            format!("\n{out}\n")
        }
        "admin-sentry-status" => {
            let s = get(&l, "status").clone();
            let row = |label: String, value: &Value, mono: bool| format!(
                "<div class=\"flex items-center justify-between py-3 border-b u-border last:border-0\"><span class=\"text-sm u-text-2\">{label}</span><span class=\"text-sm font-semibold u-text-1{}\">{}</span></div>",
                if mono { " u-mono" } else { "" }, esc_html_q(value));
            let yn = |b: bool| if b { t("snt_yes") } else { t("snt_no") };
            let mut body = format!("\n<div class=\"max-w-4xl mx-auto space-y-6\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <h2 class=\"text-2xl font-semibold u-text-1\">{}</h2>\n            <p class=\"u-text-2 mt-1 text-sm\">{}</p>\n        </div>\n        {}\n    </div>\n\n    {}\n    {}\n\n    ",
                t("ap5_sentry_monitoring"), t("snt_subtitle"),
                if truthy(&s) && truthy(get(&s, "enabled")) {
                    format!("<span class=\"px-4 py-2 u-r-card text-sm font-bold u-bg-success-soft u-success\"><i class=\"fas fa-circle-check\"></i> {}</span>", t("snt_active"))
                } else {
                    format!("<span class=\"px-4 py-2 u-r-card text-sm font-bold u-bg-elevated u-text-2\"><i class=\"fas fa-circle-pause\"></i> {}</span>", t("snt_inactive"))
                },
                if truthy(get(&l, "error")) {
                    format!("<div class=\"u-bg-danger-soft border u-border-danger u-danger px-5 py-4 u-r-card text-sm\">❌ {}</div>", esc_html_q(get(&l, "error")))
                } else { String::new() },
                if truthy(get(&l, "testSent")) {
                    format!("<div class=\"u-bg-success-soft border u-border-success u-success px-5 py-4 u-r-card text-sm\">✅ {}</div>", t("snt_test_sent"))
                } else { String::new() });
            if truthy(&s) {
                body += &format!("\n    <div class=\"ui-card p-6\">\n        <h3 class=\"text-sm font-bold u-text-1 mb-2\">{}</h3>\n        {}\n        {}\n        {}\n        {}\n        {}\n        {}\n        {}\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"text-sm font-bold u-text-1 mb-3\">{}</h3>\n        <div class=\"u-bg-subtle u-r-card p-4 font-mono text-xs u-text-2 leading-relaxed overflow-x-auto\">\nSENTRY_DSN=https://xxxx@oXXX.ingest.sentry.io/XXXX   <span class=\"u-text-2\"># {}</span><br>\nSENTRY_ENABLED=false                                  <span class=\"u-text-2\"># {}</span><br>\nSENTRY_ENVIRONMENT=production                         <span class=\"u-text-2\"># {}</span><br>\nSENTRY_RELEASE=1.2.3                                  <span class=\"u-text-2\"># {}</span><br>\nSENTRY_TRACES_SAMPLE_RATE=0.1                         <span class=\"u-text-2\"># {}</span><br>\nSENTRY_PROFILES_SAMPLE_RATE=0                         <span class=\"u-text-2\"># {}</span>\n        </div>\n        <p class=\"text-xs u-text-2 mt-3\">{}</p>\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"text-sm font-bold u-text-1 mb-2\">{}</h3>\n        <p class=\"text-xs u-text-2 mb-4\">{}</p>\n        <form method=\"POST\" action=\"/admin/sentry-status/test-error\">\n            <button type=\"submit\" class=\"px-5 py-2.5 {} u-text-1 u-r-card text-sm font-semibold\" {}>\n                <i class=\"fas fa-bug\"></i> {}\n            </button>\n        </form>\n    </div>\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"text-sm font-bold u-text-1 mb-2\">{}</h3>\n        <ul class=\"text-xs u-text-2 space-y-1.5 list-disc pl-4\">\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n        </ul>\n    </div>\n    ",
                    t("snt_config"),
                    row(t("snt_dsn_configured"), &json!(yn(truthy(get(&s, "dsnConfigured")))), false),
                    if truthy(get(&s, "dsnMasked")) { row(t("snt_dsn_masked"), get(&s, "dsnMasked"), true) } else { String::new() },
                    row(t("ap5_environment"), get(&s, "environment"), false),
                    row(t("ap5_release"), get(&s, "release"), true),
                    row(t("ap5_traces_sample_rate"), get(&s, "tracesSampleRate"), false),
                    row(t("ap5_profiles_sample_rate"), get(&s, "profilesSampleRate"), false),
                    row(t("snt_init_done"), &json!(yn(truthy(get(&s, "initialized")))), false),
                    t("snt_env_vars"), t("snt_env_dsn"), t("snt_env_disable"), t("snt_env_default"),
                    t("snt_env_release"), t("snt_env_traces"), t("snt_env_profiles"), t("snt_restart_hint"),
                    t("snt_test_event"), t("snt_test_desc"),
                    if truthy(get(&s, "enabled")) { "u-bg-brand-grad u-on-brand" } else { "u-bg-elevated cursor-not-allowed" },
                    if truthy(get(&s, "enabled")) { "" } else { "disabled" },
                    t("snt_send_test"), t("snt_monitored"),
                    t("snt_mon_http"), t("snt_mon_promise"), t("snt_mon_queue"), t("snt_mon_cron"),
                    t("snt_mon_pg"), t("snt_mon_user"), t("snt_mon_redact"));
            }
            body += "\n</div>\n";
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "sentry-status",
                "title": t("ap5_sentry_monitoring"), "active": "sentry-status", "body": body}));
            format!("\n{out}\n")
        }
        "admin-bot-monitoring" => {
            let risk_map = |k: &str| get(&l, "byRisk").as_array().cloned().unwrap_or_default().iter()
                .find(|r| get(r, "risk_level").as_str() == Some(k))
                .map_or(0.0, |r| { let n = js_num_str(&text(get(r, "cnt"))); if n.is_nan() { 0.0 } else { n } });
            let endpoints = get(&l, "byEndpoint").as_array().cloned().unwrap_or_default();
            let ep_html = if endpoints.is_empty() {
                format!("<p class=\"u-text-2 text-sm\">{}</p>", t("ash_no_data"))
            } else {
                endpoints.iter().map(|e| format!(
                    "<div class=\"flex justify-between text-sm py-1 border-b u-border\"><span>{}</span><b>{}</b></div>",
                    esc_html_q(get(e, "endpoint")), text(get(e, "cnt")))).collect::<String>()
            };
            let logs = get(&l, "recentLogs").as_array().cloned().unwrap_or_default();
            let rows = if logs.is_empty() {
                format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("abm_no_detections"))
            } else {
                logs.iter().map(|x| format!("\n          <tr class=\"\">\n            <td class=\"whitespace-nowrap is-muted is-nowrap\">{}</td>\n            <td class=\"font-mono u-mono\">{}</td>\n            <td class=\"\">{}</td>\n            <td class=\"\"><span class=\"u-bold {}\">{}</span></td>\n            <td class=\"max-w-xs truncate is-muted\" title=\"{}\">{}</td>\n            <td class=\"\">{}</td>\n          </tr>\n        ",
                    us_dhaka(x.get("created_at")), esc_html_q(get(x, "ip")), esc_html_q(get(x, "endpoint")),
                    match get(x, "risk_level").as_str() { Some("high") => "u-danger", Some("medium") => "u-warning", _ => "u-text-2" },
                    esc_html_q(&json!(or(get(x, "risk_level"), "-"))),
                    esc_html_q(get(x, "reason")),
                    esc_html_q(&json!(slice_utf16(&or(get(x, "reason"), ""), 60))),
                    if truthy(get(x, "blocked")) {
                        format!("<span class=\"u-danger font-bold\">{}</span>", t("abm_yes"))
                    } else { format!("<span class=\"u-text-2\">{}</span>", t("abm_no")) })).collect::<String>()
            };
            let stats = get(&l, "statsToday").clone();
            let ip_counts = get(&l, "ipRuleCounts").clone();
            let body = format!("\n<div class=\"max-w-7xl mx-auto\">\n  <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n    <div>\n      <p class=\"text-sm u-text-2\">{}</p>\n    </div>\n    <div class=\"flex gap-2\">\n      <a href=\"/admin/bot-logs\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-list\"></i> {}</a>\n      <a href=\"/admin/bot-monitoring/ip-rules\" class=\"ui-btn ui-btn--soft-warning\"><i class=\"fas fa-shield-halved\"></i> {}</a>\n    </div>\n  </div>\n\n  <div class=\"grid grid-cols-2 md:grid-cols-4 gap-4 mb-6\">\n    <div class=\"ui-card p-5\">\n      <p class=\"text-xs font-semibold u-text-2 uppercase\">{}</p>\n      <p class=\"text-2xl font-bold u-text-1 mt-1\">{}</p>\n    </div>\n    <div class=\"ui-card p-5\">\n      <p class=\"text-xs font-semibold u-text-2 uppercase\">{}</p>\n      <p class=\"text-2xl font-bold u-danger mt-1\">{}</p>\n    </div>\n    <div class=\"ui-card p-5\">\n      <p class=\"text-xs font-semibold u-text-2 uppercase\">{}</p>\n      <p class=\"text-2xl font-bold u-text-1 mt-1\">{}</p>\n    </div>\n    <div class=\"ui-card p-5\">\n      <p class=\"text-xs font-semibold u-text-2 uppercase\">{}</p>\n      <p class=\"text-2xl font-bold u-success mt-1\">{}</p>\n    </div>\n  </div>\n\n  <div class=\"grid grid-cols-1 md:grid-cols-2 gap-5 mb-6\">\n    <div class=\"ui-card p-5\">\n      <p class=\"text-sm font-bold u-text-1 mb-3\">{}</p>\n      <div class=\"flex gap-4\">\n        <div><span class=\"inline-block w-2.5 h-2.5 rounded-full js1\"></span> {} <b>{}</b></div>\n        <div><span class=\"inline-block w-2.5 h-2.5 rounded-full js2\"></span> {} <b>{}</b></div>\n        <div><span class=\"inline-block w-2.5 h-2.5 rounded-full js3\"></span> {} <b>{}</b></div>\n      </div>\n    </div>\n    <div class=\"ui-card p-5\">\n      <p class=\"text-sm font-bold u-text-1 mb-3\">{}</p>\n      {ep_html}\n    </div>\n  </div>\n\n  <div class=\"ui-card overflow-x-auto\">\n    <div class=\"p-4 border-b u-border font-bold u-text-1 text-sm\">{}</div>\n    <table class=\"ui-table ui-table--cards\">\n      <thead><tr class=\"text-left is-muted\">\n        <th class=\"\">{}</th><th class=\"\">IP</th><th class=\"\">{}</th><th class=\"\">{}</th><th class=\"\">{}</th><th class=\"\">{}</th>\n      </tr></thead>\n      <tbody>\n        {rows}\n      </tbody>\n    </table>\n  </div>\n</div>\n",
                t("abm_subtitle"), t("abm_all_logs"), t("ap5_ip_block_whitelist"),
                t("abm_today_detections"), or(get(&stats, "total"), "0"),
                t("abm_today_blocked"), or(get(&stats, "blocked"), "0"),
                t("abm_blocklisted_ip"), or(get(&ip_counts, "blocked_ips"), "0"),
                t("abm_whitelisted_ip"), or(get(&ip_counts, "whitelisted_ips"), "0"),
                t("abm_risk_7d"), t("ap5_high_2"), num_str(risk_map("high")),
                t("ap5_medium_2"), num_str(risk_map("medium")),
                t("ap5_low_2"), num_str(risk_map("low")),
                t("abm_endpoint_7d"), t("abm_recent_20"),
                t("abm_col_time"), t("abm_col_endpoint"), t("abm_col_risk"),
                t("abm_col_reason"), t("abm_col_blocked"));
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "bot-monitoring",
                "title": t("ap5_bot_monitoring"), "active": "bot-monitoring", "body": body}));
            format!("\n{out}\n")
        }
        "admin-cache" => {
            let s = if truthy(get(&l, "cacheStats")) { get(&l, "cacheStats").clone() } else { json!({}) };
            let cats = get(&s, "categories").as_array().cloned().unwrap_or_default();
            let rows = if cats.is_empty() {
                format!("<tr><td colspan=\"3\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aca_no_cached"))
            } else {
                cats.iter().map(|c| format!(
                    "<tr class=\"\"><td class=\"\">{}</td><td class=\"u-strong\">{}</td><td class=\"text-right is-right\"><form class=\"js1\" method=\"POST\" action=\"/admin/cache/clear\" data-confirm=\"{}\"><input type=\"hidden\" name=\"pattern\" value=\"{}\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form></td></tr>",
                    format!("{}<div class=\"text-xs u-text-2 font-mono\">{}</div>",
                        esc_html_q(get(c, "label")), esc_html_q(get(c, "pattern"))),
                    text(get(c, "count")), t("aca_clear_confirm"), esc_html_q(get(c, "pattern")), t("ap5_clear")))
                    .collect::<String>()
            };
            let connected = truthy(get(&s, "connected"));
            let body = format!("\n<div class=\"max-w-5xl mx-auto\">\n    <div class=\"flex items-center justify-between mb-6 flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">{}</p>\n        </div>\n        {}\n    </div>\n\n    <div class=\"grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 mb-6\">\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">{}</p>\n            <p class=\"mt-2 text-lg font-bold {}\">\n                <i class=\"fas fa-circle text-xs\"></i> {}\n            </p>\n            <p class=\"text-xs u-text-2 mt-1\">{}</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">{}</p>\n            <p class=\"mt-2 text-2xl font-bold u-text-1\">{}</p>\n            <p class=\"text-xs u-text-2 mt-1\">{} {}</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">{}</p>\n            <p class=\"mt-2 text-2xl font-bold u-brand\">{}</p>\n            <p class=\"text-xs u-text-2 mt-1\">{} hits / {} misses ({})</p>\n        </div>\n        <div class=\"ui-card p-5\">\n            <p class=\"text-sm font-medium u-text-2\">{}</p>\n            <p class=\"mt-2 text-2xl font-bold u-text-1\">{}</p>\n            {}\n        </div>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto mb-6\">\n        <div class=\"px-6 py-4 border-b u-border flex items-center justify-between\">\n            <h2 class=\"font-semibold u-text-1\">{}</h2>\n            <form method=\"POST\" action=\"/admin/cache/clear\" data-confirm=\"{}\">\n                <input type=\"hidden\" name=\"pattern\" value=\"*\">\n                <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger\"><i class=\"fas fa-trash\"></i> {}</button>\n            </form>\n        </div>\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-right is-right is-muted\">{}</th>\n                </tr>\n            </thead>\n            <tbody>{rows}</tbody>\n        </table>\n    </div>\n\n    <div class=\"u-bg-subtle border u-border u-r-card p-5 text-sm u-text-2\">\n        <p class=\"font-semibold u-text-1 mb-2\">{}</p>\n        <ul class=\"list-disc list-inside space-y-1\">\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n            <li>{}</li>\n        </ul>\n    </div>\n</div>\n",
                t("aca_subtitle"),
                if truthy(get(&l, "cleared")) {
                    format!("<span class=\"px-4 py-2 u-bg-success-soft u-success u-r-card text-sm font-semibold\"><i class=\"fas fa-check-circle\"></i> {} {}</span>",
                        esc_html_q(get(&l, "cleared")), t("aca_cleared_suffix"))
                } else { String::new() },
                t("ap5_redis_status"), if connected { "u-success" } else { "u-danger" },
                if connected { "Connected" } else if truthy(get(&s, "enabled")) { "Disconnected" } else { "Disabled" },
                esc_html_q(&json!(or(get(&s, "host"), "-"))),
                t("ap5_total_cached_keys"), or(get(&s, "totalKeys"), "0"),
                t("ap5_memory_2"), esc_html_q(&json!(or(get(&s, "memoryUsed"), "N/A"))),
                t("ap5_hit_rate"),
                match s.get("hitRatePercent") { Some(v) if !v.is_null() => format!("{}%", text(v)), _ => "N/A".into() },
                or(get(&s, "hits"), "0"), or(get(&s, "misses"), "0"), t("aca_since_start"),
                t("ap5_total_writes"), or(get(&s, "sets"), "0"),
                if !connected {
                    format!("<p class=\"text-xs u-warning mt-1\"><i class=\"fas fa-triangle-exclamation\"></i> {}</p>", t("aca_fallback"))
                } else { String::new() },
                t("ap5_cache_categories"), t("aca_clear_all_confirm"), t("ap5_clear_all_cache"),
                t("ap5_category"), t("ap5_keys"), t("ap5_action"),
                t("aca_ttl_heading"), t("aca_ttl_1"), t("aca_ttl_2"), t("aca_ttl_3"), t("aca_ttl_4"), t("aca_ttl_5"));
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "cache",
                "title": t("ap5_cache_management"), "active": "cache", "body": body}));
            format!("\n{out}\n")
        }
        "admin-api-keys" => {
            let keys = get(&l, "keys").as_array().cloned().unwrap_or_default();
            let fmt = |v: Option<&Value>| match v { Some(x) if truthy(x) => us_date(Some(x), false), _ => "-".into() };
            let mut rows = String::new();
            for k in &keys {
                let expired = truthy(get(k, "expires_at"))
                    && date_ms(k.get("expires_at")).is_some_and(|ms| (ms as f64) < now_ms());
                let badge = if !truthy(get(k, "enabled")) {
                    "<span class=\"ui-badge ui-badge--neutral\">REVOKED</span>"
                } else if expired {
                    "<span class=\"ui-badge ui-badge--warning\">EXPIRED</span>"
                } else { "<span class=\"ui-badge ui-badge--success\">ACTIVE</span>" };
                let scopes = get(k, "scopes").as_array().cloned().unwrap_or_default().iter()
                    .map(|x| format!("<span class=\"px-2 py-0.5 text-[11px] font-semibold rounded u-bg-brand-soft u-brand border u-border-brand mr-1\">{}</span>", esc_html_q(x)))
                    .collect::<String>();
                rows += &format!("<tr class=\"align-top\"><td class=\"\"><div class=\"font-semibold u-text-1 text-sm\">{}</div><div class=\"text-xs u-text-2 mt-1\">{}</div></td><td class=\"\">{scopes}</td><td class=\"\">{badge}</td><td class=\"is-muted\">{}</td><td class=\"is-muted\">{}</td><td class=\"is-muted\">{} &middot; {}</td><td class=\"text-center is-center\"><div class=\"flex gap-1.5 justify-center\"><form class=\"js1\" method=\"POST\" action=\"/admin/api-keys/{}/toggle\"><button type=\"submit\" class=\"px-3 py-1.5 text-xs font-semibold u-r-ctl {} u-text-1\">{}</button></form>{}</div></td></tr>",
                    esc_html_q(get(k, "name")), esc_html_q(&json!(or(get(k, "description"), ""))),
                    if truthy(get(k, "last_used")) { fmt(k.get("last_used")) } else { t("aak_never_used") },
                    if truthy(get(k, "expires_at")) { fmt(k.get("expires_at")) } else { t("aak_no_expiry") },
                    esc_html_q(&json!(or(get(k, "created_by_username"), "System"))), fmt(k.get("created_at")),
                    text(get(k, "id")),
                    if truthy(get(k, "enabled")) { "u-bg-elevated u-hover-bg" } else { "u-bg-success-soft u-success" },
                    if truthy(get(k, "enabled")) { "Disable" } else { "Enable" },
                    if truthy(get(k, "enabled")) {
                        format!("<form class=\"js1\" method=\"POST\" action=\"/admin/api-keys/{}/revoke\" data-confirm=\"{}\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form>",
                            text(get(k, "id")), t("aak_revoke_confirm"), t("ap5_revoke"))
                    } else { String::new() });
            }
            if rows.is_empty() {
                rows = format!("<tr><td colspan=\"7\" class=\"text-center is-center is-muted\">{}</td></tr>", t("aak_no_keys"));
            }
            let body = format!("\n<div class=\"max-w-7xl mx-auto space-y-6\">\n    <div>\n        <p class=\"u-text-2 mt-1 text-sm\">{}</p>\n    </div>\n\n    {}\n\n    <div class=\"ui-card p-6\">\n        <h3 class=\"font-semibold u-text-1 mb-4\"><i class=\"fas fa-plus u-brand mr-2\"></i>{}</h3>\n        <form method=\"POST\" action=\"/admin/api-keys/create\" class=\"space-y-4\">\n            <div class=\"grid grid-cols-1 md:grid-cols-2 gap-4\">\n                <input type=\"text\" name=\"name\" required placeholder=\"{}\" class=\"ui-input\">\n                <input type=\"number\" name=\"expires_in_days\" placeholder=\"{}\" class=\"ui-input\">\n            </div>\n            <textarea name=\"description\" placeholder=\"{}\" class=\"ui-textarea w-full\" rows=\"2\"></textarea>\n            <div>\n                <label class=\"text-xs font-medium u-text-2 uppercase block mb-2\">{}</label>\n                <div class=\"flex flex-wrap gap-4\">\n                    <label class=\"flex items-center gap-2 text-sm\"><input type=\"checkbox\" name=\"scopes\" value=\"read:matches\"> read:matches</label>\n                    <label class=\"flex items-center gap-2 text-sm\"><input type=\"checkbox\" name=\"scopes\" value=\"read:leaderboard\"> read:leaderboard</label>\n                    <label class=\"flex items-center gap-2 text-sm\"><input type=\"checkbox\" name=\"scopes\" value=\"read:tournaments\"> read:tournaments</label>\n                </div>\n            </div>\n            <button type=\"submit\" class=\"ui-btn ui-btn--primary\">{}</button>\n        </form>\n    </div>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-center is-center is-muted\">{}</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">{rows}</tbody>\n        </table>\n    </div>\n</div>\n",
                t("aak_subtitle"),
                if truthy(get(&l, "newKey")) {
                    format!("\n    <div class=\"u-bg-success-soft border u-border-success u-r-card p-6\">\n        <h3 class=\"font-semibold u-success mb-2\"><i class=\"fas fa-circle-check mr-2\"></i>{}</h3>\n        <p class=\"text-sm u-success mb-3\">⚠️ {}</p>\n        <div class=\"ui-card px-4 py-3 font-mono text-sm break-all select-all\">{}</div>\n    </div>",
                        t("aak_created"), t("aak_once_warning"), text(get(&l, "newKey")))
                } else { String::new() },
                t("aak_create_new"), t("aak_name_placeholder"), t("aak_expiry_placeholder"),
                t("aak_desc_placeholder"), t("aak_scopes"), t("aak_create"),
                t("ap5_name"), t("ap5_scopes"), t("ap5_status"), t("ap5_last_used"),
                t("ap5_expires"), t("ap5_created"), t("ap5_actions"));
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "api-keys",
                "title": t("ap5_api_key_management"), "active": "api-keys", "body": body}));
            format!("\n{out}\n")
        }
        "admin-notification-templates" => {
            let list = get(&l, "list").as_array().cloned().unwrap_or_default();
            let f = if truthy(get(&l, "filters")) { get(&l, "filters").clone() }
                else { json!({"channel": "", "lang": "", "q": ""}) };
            let mut rows = String::new();
            for tpl in &list {
                let (cls, label) = match get(tpl, "channel").as_str() {
                    Some("email") => ("u-bg-brand-soft u-brand", "📧 Email".to_string()),
                    Some("sms") => ("u-bg-info-soft u-info", "📱 SMS".to_string()),
                    Some("in_app") => ("u-bg-success-soft u-success", "🔔 In-App".to_string()),
                    _ => ("u-bg-elevated", text(get(tpl, "channel"))),
                };
                let body_text = {
                    let raw = or(get(tpl, "body"), "");
                    let mut stripped = String::new();
                    let mut rest = raw.as_str();
                    while let Some(i) = rest.find('<') {
                        stripped += &rest[..i];
                        match rest[i..].find('>') {
                            Some(j) if j > 1 => { stripped.push(' '); rest = &rest[i + j + 1..]; }
                            _ => { stripped.push('<'); rest = &rest[i + 1..]; }
                        }
                    }
                    stripped += rest;
                    slice_utf16(&stripped, 80)
                };
                rows += &format!("<tr class=\"align-top\"><td class=\"\"><span class=\"px-2.5 py-1 text-xs font-bold rounded-full {cls}\">{label}</span></td><td class=\"\"><span class=\"px-2 py-0.5 text-[10px] font-bold rounded u-bg-elevated u-text-2 uppercase\">{}</span></td><td class=\"\"><div class=\"font-semibold u-text-1 text-sm\">{}</div><div class=\"text-xs u-text-2 font-mono\">{}</div></td><td class=\"max-w-xs truncate is-muted\">{}...</td><td class=\"\"><span class=\"px-2.5 py-1 text-xs font-bold rounded-full {}\">{}</span></td><td class=\"text-right whitespace-nowrap is-right is-nowrap\"><a href=\"/admin/notification-templates/{}/edit\" class=\"ui-btn ui-btn--soft-brand ui-btn--sm mr-1.5\">{}</a><form class=\"js1\" method=\"POST\" action=\"/admin/notification-templates/{}/delete\" data-confirm=\"{}\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form></td></tr>",
                    esc_html_q(get(tpl, "lang")), esc_html_q(get(tpl, "name")),
                    esc_html_q(get(tpl, "template_key")), esc_html_q(&json!(body_text)),
                    if truthy(get(tpl, "is_active")) { "u-bg-success-soft u-success" } else { "u-bg-elevated u-text-2" },
                    if truthy(get(tpl, "is_active")) { t("tg_active") } else { t("snt_inactive") },
                    text(get(tpl, "id")), t("ap5_edit"), text(get(tpl, "id")),
                    t("ant_delete_confirm"), t("ap5_delete"));
            }
            if rows.is_empty() {
                rows = format!("<tr><td colspan=\"6\" class=\"text-center is-center is-muted\">{}</td></tr>", t("ant_no_templates"));
            }
            let sel = |k: &str, v: &str| if get(&f, k).as_str() == Some(v) { "selected" } else { "" };
            let body = format!("\n<div class=\"max-w-6xl mx-auto space-y-5\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <p class=\"u-text-2 mt-1 text-sm\">{}</p>\n        </div>\n        <a href=\"/admin/notification-templates/new\" class=\"ui-btn ui-btn--secondary\">\n            <i class=\"fas fa-plus mr-1\"></i> {}\n        </a>\n    </div>\n\n    {}\n\n    <form method=\"GET\" class=\"ui-card p-4 flex flex-wrap gap-3 items-center\">\n        <select name=\"channel\" class=\"ui-select\">\n            <option value=\"\">{}</option>\n            <option value=\"email\" {}>{}</option>\n            <option value=\"sms\" {}>SMS</option>\n            <option value=\"in_app\" {}>{}</option>\n        </select>\n        <select name=\"lang\" class=\"ui-select\">\n            <option value=\"\">{}</option>\n            <option value=\"bn\" {}>{}</option>\n            <option value=\"en\" {}>{}</option>\n        </select>\n        <input type=\"text\" name=\"q\" value=\"{}\" placeholder=\"{}\" class=\"ui-input flex-1 min-w-[180px]\">\n        <button type=\"submit\" class=\"ui-btn ui-btn--secondary\">{}</button>\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead>\n                <tr class=\"text-left is-muted\">\n                    <th class=\"\">{}</th>\n                    <th class=\"\">{}</th>\n                    <th class=\"\">{}</th>\n                    <th class=\"\">{}</th>\n                    <th class=\"\">{}</th>\n                    <th class=\"text-right is-right\">{}</th>\n                </tr>\n            </thead>\n            <tbody>{rows}</tbody>\n        </table>\n    </div>\n</div>\n",
                t("ant_subtitle"), t("ntf_new_title"),
                if truthy(get(&l, "error")) {
                    format!("<div class=\"px-4 py-3 u-bg-danger-soft u-danger u-r-card text-sm font-medium\">❌ {}</div>", esc_html_q(get(&l, "error")))
                } else { String::new() },
                t("ant_all_channels"), sel("channel", "email"), t("ap5_email"),
                sel("channel", "sms"), sel("channel", "in_app"), t("ap5_in_app"),
                t("ant_all_langs"), sel("lang", "bn"), t("ntf_bengali"),
                sel("lang", "en"), t("ap5_english"),
                esc_html_q(get(&f, "q")), t("ant_search_placeholder"), t("st_filter"),
                t("ntf_channel"), t("ntf_language"), t("ant_col_name"), t("ant_col_body"),
                t("dep_col_status"), t("dep_col_action"));
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "notification-templates",
                "title": t("ap5_notification_templates"), "active": "notification-templates", "body": body}));
            format!("\n{out}\n")
        }
        "admin-queue-dlq" => {
            let jobs = get(&l, "jobs").as_array().cloned().unwrap_or_default();
            let f = if truthy(get(&l, "filters")) { get(&l, "filters").clone() } else { json!({}) };
            let mut rows = String::new();
            for j in &jobs {
                let payload = match get(j, "payload") {
                    Value::String(s) => serde_json::from_str::<Value>(s).ok()
                        .map(|v| slice_utf16(&js_json(&v), 80)).unwrap_or_default(),
                    v => slice_utf16(&js_json(v), 80),
                };
                let payload = esc_html_q(&json!(payload));
                rows += &format!("<tr class=\"align-top\"><td class=\"is-muted\">#{}</td><td class=\"\"><span class=\"ui-badge ui-badge--brand\">{}</span></td><td class=\"font-mono max-w-xs truncate is-muted u-mono\" title=\"{payload}\">{payload}</td><td class=\"is-muted\">{} / {}</td><td class=\"max-w-xs truncate u-danger\" title=\"{}\">{}</td><td class=\"is-muted\">{}</td><td class=\"text-center is-center\"><div class=\"flex items-center justify-center gap-2\"><form class=\"js1\" method=\"POST\" action=\"/admin/queue-dlq/{}/requeue\"><button type=\"submit\" class=\"ui-btn ui-btn--primary ui-btn--sm\">{}</button></form><form class=\"js1\" method=\"POST\" action=\"/admin/queue-dlq/{}/purge\" data-confirm=\"{}\"><button type=\"submit\" class=\"ui-btn ui-btn--soft-danger ui-btn--sm\">{}</button></form></div></td></tr>",
                    text(get(j, "id")), esc_html_q(get(j, "type")),
                    text(get(j, "attempts")), text(get(j, "max_attempts")),
                    esc_html_q(&json!(or(get(j, "last_error"), ""))),
                    esc_html_q(&json!(or(get(j, "last_error"), "-"))),
                    if truthy(get(j, "dead_lettered_at")) { us_date(j.get("dead_lettered_at"), true) } else { "-".into() },
                    text(get(j, "id")), t("ap5_requeue"), text(get(j, "id")),
                    t("adq_purge_confirm"), t("ap5_purge"));
            }
            if rows.is_empty() {
                rows = format!("<tr><td colspan=\"7\" class=\"text-center is-center is-muted\">{}</td></tr>", t("adq_empty"));
            }
            let types = get(&l, "types").as_array().cloned().unwrap_or_default();
            let options = types.iter().map(|x| format!("<option value=\"{}\" {}>{}</option>",
                text(x), if get(&f, "type") == x { "selected" } else { "" }, text(x))).collect::<String>();
            let page = js_num(l.get("page"));
            let total_pages = js_num(l.get("totalPages"));
            let body = format!("\n<div class=\"max-w-7xl mx-auto space-y-6\">\n    <div class=\"flex items-center justify-between flex-wrap gap-3\">\n        <div>\n            <h1 class=\"text-2xl font-semibold u-text-1\">{}</h1>\n            <p class=\"u-text-2 mt-1 text-sm\">{}</p>\n        </div>\n        <a href=\"/admin/queue-jobs\" class=\"ui-btn ui-btn--secondary\">\n            <i class=\"fas fa-arrow-left mr-1\"></i>{}\n        </a>\n    </div>\n\n    <form method=\"GET\" action=\"/admin/queue-dlq\" class=\"flex flex-wrap gap-3\">\n        <select name=\"type\" class=\"ui-select\">\n            <option value=\"\">{}</option>\n            {options}\n        </select>\n        <button type=\"submit\" class=\"ui-btn ui-btn--primary\">{}</button>\n        {}\n        {}\n    </form>\n\n    <div class=\"ui-card overflow-x-auto\">\n        <table class=\"ui-table ui-table--cards\">\n            <thead class=\"\">\n                <tr>\n                    <th class=\"text-left is-muted\">ID</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-left is-muted\">{}</th>\n                    <th class=\"text-center is-center is-muted\">{}</th>\n                </tr>\n            </thead>\n            <tbody class=\"divide-y u-divide\">{rows}</tbody>\n        </table>\n    </div>\n\n    <div class=\"flex justify-center gap-3\">\n        {}\n        <span class=\"px-4 py-2 text-sm u-text-2\">{}</span>\n        {}\n    </div>\n</div>\n",
                t("ap5_dead_letter_queue"), t("adq_subtitle"), t("ap5_job_queue_dashboard"),
                t("ash_all_types"), t("st_filter"),
                if truthy(get(&f, "type")) {
                    format!("<a href=\"/admin/queue-dlq\" class=\"ui-btn ui-btn--secondary\">{}</a>", t("adg_reset"))
                } else { String::new() },
                if !jobs.is_empty() {
                    format!("\n        <form method=\"POST\" action=\"/admin/queue-dlq/purge-all\" data-confirm=\"{}\" class=\"flex items-center gap-2 ml-auto\">\n            <select name=\"olderThanDays\" class=\"ui-select\">\n                <option value=\"\">{}</option>\n                <option value=\"7\">{}</option>\n                <option value=\"30\">{}</option>\n            </select>\n            <button type=\"submit\" class=\"ui-btn ui-btn--soft-danger\"><i class=\"fas fa-trash mr-1\"></i>{}</button>\n        </form>",
                        t("adq_purge_all_confirm"), t("adq_all"), t("adq_older_7"), t("adq_older_30"), t("adq_purge_all"))
                } else { String::new() },
                t("ap5_type"), t("ap5_payload"), t("ap5_attempts"), t("ap5_last_error"),
                t("ap5_dead_lettered_at"), t("ap5_actions"),
                if page > 1.0 {
                    format!("<a href=\"/admin/queue-dlq?page={}\" class=\"ui-btn ui-btn--secondary\">← {}</a>",
                        num_str(page - 1.0), t("aal_prev_page"))
                } else { String::new() },
                js_replace(&js_replace(&t("ash_page_x_y"), "{page}", &string_of(l.get("page"))),
                    "{pages}", &string_of(l.get("totalPages"))),
                if page < total_pages {
                    format!("<a href=\"/admin/queue-dlq?page={}\" class=\"ui-btn ui-btn--secondary\">{} →</a>",
                        num_str(page + 1.0), t("aal_next_page"))
                } else { String::new() });
            let out = admin_layout(root, &l, lang, stamp, json!({"pageId": "queue-dlq",
                "title": t("ap5_dead_letter_queue"), "active": "queue-jobs", "body": body}));
            format!("\n{out}\n")
        }
        _ => String::new(),
    }
}
const SHORTCUT_CSS: &str = "/* Shortcuts Menu Bar */\n.shortcut-bar {\n  display: grid;\n  grid-template-columns: repeat(4, 1fr);\n  gap: 4px;\n  margin: 0 0 12px 0;\n  background: var(--bg-card);\n  border-top: 1px solid var(--border-glass);\n  border-bottom: 1px solid var(--border-glass);\n  border-radius: 0;\n  padding: 7px 0;\n}\n\n.shortcut-item {\n  display: flex;\n  flex-direction: column;\n  align-items: center;\n  text-decoration: none;\n  transition: transform 0.15s ease, opacity 0.15s ease;\n  padding: 0;\n  border-radius: 0;\n  background: transparent;\n  border: none;\n}\n\n.shortcut-item:hover {\n  transform: translateY(-1px);\n  opacity: 0.85;\n}\n\n.shortcut-icon-wrapper {\n  width: auto;\n  height: auto;\n  border-radius: 0;\n  background: none;\n  display: flex;\n  align-items: center;\n  justify-content: center;\n  font-size: 18px;\n  color: var(--text-accent);\n  margin-bottom: 3px;\n  box-shadow: none;\n}\n\n.shortcut-label {\n  font-size: 10px;\n  font-weight: 500;\n  color: var(--text-main);\n  text-align: center;\n  letter-spacing: 0.1px;\n}\n\n";
const HUB_CSS: &str = "  .home-hub { margin: 4px 12px 14px; padding: 12px; border-radius: 14px; background: var(--bg-surface); border: 1px solid var(--border-glass); }\n  .hh-head { display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 6px 12px; margin-bottom: 8px; }\n  .hh-head h3 { margin: 0; font-size: 15px; line-height: 1.3; min-width: 0; overflow-wrap: anywhere; }\n  .hh-head a { font-size: 12px; color: var(--gold); text-decoration: none; font-weight: 700; white-space: nowrap; }\n  .hh-tabs { display: flex; flex-wrap: nowrap; align-items: center; gap: 8px; overflow-x: auto; -webkit-overflow-scrolling: touch; scrollbar-width: none; margin-bottom: 10px; padding-bottom: 2px; }\n  .hh-tabs::-webkit-scrollbar { display: none; }\n  /* style.css-এর গ্লোবাল `button { background:#f42a41 !important; color:#fff !important }` এই ট্যাবগুলোকে\n     লাল করে active অবস্থা মুছে দিত; তাই বেশি specificity + !important দিয়ে হাবের নিজস্ব রং ফেরানো হলো। */\n  .home-hub .hh-tab, .home-hub .hh-select { flex: 0 0 auto; box-sizing: border-box; min-height: 34px; padding: 7px 16px; border-radius: 20px; font-family: inherit; font-weight: 700; font-size: 12px; line-height: 1.2; white-space: nowrap; cursor: pointer; background: rgba(255,255,255,.04) !important; border: 1px solid rgba(255,255,255,.08) !important; color: var(--text-muted) !important; }\n  .home-hub .hh-tab:hover { background: rgba(255,255,255,.09) !important; color: var(--text-main, #fff) !important; }\n  .home-hub .hh-tab.active, .home-hub .hh-tab.active:hover { background: var(--grad-gold) !important; color: #000 !important; border-color: transparent !important; }\n  .home-hub .hh-select { max-width: 200px; text-overflow: ellipsis; }\n  @media (max-width: 480px) {\n    .home-hub { margin: 4px 8px 12px; padding: 10px; }\n    .home-hub .hh-tab, .home-hub .hh-select { padding: 7px 12px; }\n    .home-hub .hh-select { max-width: 150px; }\n  }\n  .hh-list { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 8px; }\n  .hh-row { display: block; padding: 10px; border-radius: 10px; background: rgba(255,255,255,.03); border: 1px solid rgba(255,255,255,.06); text-decoration: none; color: inherit; }\n  .hh-top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; font-size: 10px; color: var(--text-muted); }\n  .hh-league { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-transform: uppercase; letter-spacing: .4px; font-weight: 700; }\n  .hh-live { background: #dc2626; color: #fff; font-weight: 800; padding: 1px 8px; border-radius: 8px; animation: livedot 1.4s infinite; }\n  .hh-team { display: flex; align-items: center; gap: 8px; padding: 2px 0; font-size: 13px; font-weight: 700; }\n  .hh-name { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }\n  .hh-score { color: var(--gold); }\n  .hh-logo { width: 22px; height: 22px; border-radius: 50%; object-fit: contain; flex-shrink: 0; }\n  .hh-logo-ph { display: inline-flex; align-items: center; justify-content: center; font-size: 13px; }\n  .hh-empty, .hh-more { grid-column: 1 / -1; text-align: center; padding: 14px; font-size: 12px; color: var(--text-muted); text-decoration: none; }\n";
const FEATURES_CSS: &str = "/* \"body\" প্রিফিক্স: reference-theme.css-এর `body .why-us-*` নিয়মের চেয়ে বেশি জোর দিতে */\nbody .why-us-section { padding: 0 0 5px; }\nbody .why-us-heading { text-align: center; margin-bottom: 4px; }\nbody .why-us-heading h2 {\n  font-family: 'Teko', sans-serif; font-size: 14px; font-weight: 700; letter-spacing: 0.2px; line-height: 1.1;\n  background: linear-gradient(135deg, var(--text-main) 40%, var(--gold-hover) 90%);\n  -webkit-background-clip: text; background-clip: text; color: transparent;\n  margin: 0 0 1px;\n}\nbody .why-us-heading p { font-size: 8.5px; color: var(--text-muted); margin: 0; line-height: 1.25; }\nbody .why-us-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 3px; }\n/* ট্রাস্ট ব্যাজ ছোট — মোবাইলেও এক সারিতে ৪টা */\nbody .trust-badges-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 3px; }\nbody .trust-badges-grid { margin-top: 3px; }\nbody .why-us-card {\n  display: flex; align-items: center; gap: 5px; text-align: left;\n  border-radius: 7px; padding: 3px 6px;\n}\nbody .why-us-icon {\n  width: 16px; height: 16px; margin: 0; border-radius: 5px; flex-shrink: 0; font-size: 8px;\n  display: flex; align-items: center; justify-content: center;\n}\nbody .why-us-card h3 { font-size: 9px; font-weight: 800; color: var(--text-main); margin: 0; line-height: 1.2; }\nbody .why-us-card p { font-size: 7.5px; color: var(--text-muted); line-height: 1.2; margin: 0;\n  display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }\nbody .trust-badge-item {\n  display: flex; align-items: center; gap: 3px;\n  border-radius: 7px; padding: 3px 4px; min-width: 0;\n}\nbody .trust-badge-item > i { font-size: 8px !important; width: 9px; text-align: center; flex-shrink: 0; }\nbody .trust-badge-item > div { min-width: 0; }\nbody .trust-badge-item .label { font-size: 7.5px; font-weight: 700; color: var(--text-main); line-height: 1.2; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }\nbody .trust-badge-item .sub { font-size: 6.5px; color: var(--text-muted); margin-top: 0; line-height: 1.2; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }\n@media (min-width: 640px) {\n  body .why-us-grid { grid-template-columns: repeat(4, 1fr); }\n}\n";
/// adminUi.* (page.js) — হিসাব admin_ui.rs-এ
fn ui_call(op: &str, args: Value) -> Value { crate::admin_ui::call(&json!({"op": op, "args": args})) }
fn ui_str(op: &str, args: Value) -> String { text(&ui_call(op, args)) }
fn fmt_num(v: &Value, digits: i64) -> String { ui_str("formatNumber", json!([v, digits])) }
fn fmt_money(v: &Value) -> String { ui_str("formatMoney", json!([v, Value::Null])) }
fn money_html(v: &Value, dir: Option<&str>) -> String { ui_str("moneyHtml", json!([v, dir])) }
fn status_badge(s: &Value, label: &str) -> String { ui_str("statusBadge", json!([s, label])) }
fn status_label(s: &Value, t: &dyn Fn(&str) -> String) -> String {
    let key = ui_call("statusLabelKey", json!([s]));
    if let Some(k) = key.as_str() { let v = t(k); if v != k { return v; } }
    if s.is_null() || text(s).is_empty() { "unknown".into() } else { text(s) }
}
fn initials(v: &Value) -> String { ui_str("initials", json!([v])) }
/// adminCan(key); shim __can-এ না থাকলে আগের মতো true
fn can(l: &Value, k: &str) -> bool { get(get(l, "__can"), k) != &json!(false) }
/// Date#toISOString
fn iso_time(v: &Value) -> String {
    let Some(ms) = date_ms(Some(v)) else { return String::new() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{sec:02}.{:03}Z", ms.rem_euclid(1000))
}
/// adminUi.relTime (page.js)
fn rel_time(v: &Value, t: &dyn Fn(&str) -> String) -> String {
    let ms = date_ms(Some(v));
    let r = ui_call("relTime", json!([ms, now_ms()]));
    let Some(kind) = r.get("kind").and_then(Value::as_str) else { return text(&r) };
    let tr = |k: &str, fb: &str| { let v = t(k); if v != k { v } else { fb.into() } };
    match kind {
        "just_now" => tr("aui_time_just_now", "just now"),
        "date" => iso_time(&json!(r.get("ms").cloned().unwrap_or(Value::Null))).chars().take(10).collect(),
        _ => {
            let fb = match kind { "min" => "{n} min ago", "hr" => "{n} h ago", _ => "{n} d ago" };
            js_replace(&tr(&format!("aui_time_{kind}_ago"), fb), "{n}", &text(get(&r, "n")))
        }
    }
}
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
fn joined_day(v: Option<&Value>, en: bool) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, ..) = ymd_hms(ms);
    if en { format!("{d:02}/{m:02}/{y}") } else { bangla_digits(&format!("{d}/{m}/{y}")) }
}
/// include() — মূল locals-এর ওপর মান বসিয়ে
fn inc(root: &Path, l: &Value, lang: &str, stamp: &str, name: &str, extra: Value) -> String {
    render(root, name, &merged(l, extra).to_string(), lang, stamp)
}

#[derive(Default)]
struct DtCol {
    key: &'static str,
    label: String,
    typ: &'static str,
    align: &'static str,
    sortable: bool,
    primary: bool,
    actions: bool,
    muted: bool,
    nowrap: bool,
    head_html: Option<String>,
    dir: Option<&'static str>,
    cells: Option<Vec<String>>,
}
fn dtc(key: &'static str, label: String) -> DtCol { DtCol { key, label, ..Default::default() } }

/// views/admin/partials/ui/data-table.ejs — spec-এ dt* মান, cols-এ কলাম (render-এর ঘর cells-এ আগেই বানানো)
fn data_table(root: &Path, l: &Value, lang: &str, stamp: &str, t: &dyn Fn(&str) -> String,
              spec: &Value, rows: &[Value], cols: &[DtCol]) -> String {
    let dt_id = get(spec, "dtId");
    let search = get(spec, "dtSearch");
    let search_opt: Option<Value> = if truthy(search) {
        Some(if search.is_object() { search.clone() } else { json!({}) })
    } else { None };
    let chips = get(spec, "dtChips").as_array().cloned().unwrap_or_default();
    let mut out = format!("<div class=\"ui-card ui-table-card\" data-ui-table=\"{}\">\n  ", esc(dt_id));
    if search_opt.is_some() || !chips.is_empty() {
        out += "  <div class=\"ui-table-toolbar\">\n    ";
        if let Some(s) = &search_opt {
            let ph = if truthy(get(s, "placeholder")) { esc(get(s, "placeholder")) } else { esc(&json!(t("aui_search_table"))) };
            out += &format!("    <div class=\"ui-table-toolbar__search\">\n      <label class=\"sr-only\" for=\"{}-q\">{ph}</label>\n      <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n      <input class=\"ui-input\" type=\"search\" id=\"{}-q\" data-ui-table-search placeholder=\"{ph}\" autocomplete=\"off\">\n    </div>\n    ", esc(dt_id), esc(dt_id));
        }
        out += "    ";
        if !chips.is_empty() {
            let any_active = chips.iter().any(|c| truthy(get(c, "active")));
            out += &format!("    <div class=\"ui-table-toolbar__chips\" role=\"group\" aria-label=\"{}\">\n      <button type=\"button\" class=\"ui-chip{}\" data-ui-table-chip=\"\" aria-pressed=\"{}\">{}</button>\n      ",
                esc(&json!(t("aui_status_filter"))), if any_active { "" } else { " is-active" },
                if any_active { "false" } else { "true" }, esc(&json!(t("aui_all"))));
            for c in &chips {
                let active = truthy(get(c, "active"));
                out += &format!("      <button type=\"button\" class=\"ui-chip{}\" data-ui-table-chip=\"{}\" aria-pressed=\"{}\">{}</button>\n      ",
                    if active { " is-active" } else { "" }, esc(get(c, "value")),
                    if active { "true" } else { "false" }, esc(get(c, "label")));
            }
            out += "    </div>\n    ";
        }
        out += "  </div>\n  ";
    }
    out += &format!("  <div class=\"ui-table-scroll{}\">\n    <table class=\"ui-table ui-table--cards\" id=\"{}\">\n      ",
        if truthy(get(spec, "dtSticky")) { " ui-table-scroll--sticky" } else { "" }, esc(dt_id));
    if truthy(get(spec, "dtCaption")) {
        out += &format!("<caption class=\"sr-only\">{}</caption>", esc(get(spec, "dtCaption")));
    }
    out += "\n      <thead>\n        <tr>\n          ";
    for (ci, col) in cols.iter().enumerate() {
        let align = match col.align { "right" => "is-right", "center" => "is-center", _ => "" };
        out += &format!("          <th scope=\"col\" class=\"{align}\"");
        if col.sortable { out += &format!(" aria-sort=\"none\" data-sort-col=\"{ci}\""); }
        out += ">";
        if col.sortable {
            out += &format!("<button type=\"button\" class=\"ui-sort\" data-ui-sort><span>{}</span><i class=\"fas fa-sort ui-sort__icon\" aria-hidden=\"true\"></i></button>", esc(&json!(col.label)));
        } else if let Some(h) = &col.head_html {
            out += h;
        } else if col.actions {
            let label = if col.label.is_empty() { t("aui_actions") } else { col.label.clone() };
            out += &format!("<span class=\"sr-only\">{}</span>", esc(&json!(label)));
        } else {
            out += &esc(&json!(col.label));
        }
        out += "</th>\n          ";
    }
    out += "        </tr>\n      </thead>\n      <tbody>\n        ";
    let chip_key = get(spec, "dtChipKey");
    for (ri, row) in rows.iter().enumerate() {
        let mut attrs = serde_json::Map::new();
        if truthy(chip_key) {
            let v = row.get(chip_key.as_str().unwrap_or(""));
            attrs.insert("data-chip".into(), json!(match v { None | Some(Value::Null) => String::new(), Some(x) => text(x) }));
        }
        out += &format!("        <tr{}>\n          ", ui_str("attrs", json!([Value::Object(attrs)])));
        for col in cols {
            let v = row.get(col.key).cloned().unwrap_or(Value::Null);
            let present = row.get(col.key).is_some();
            let label = if col.primary || col.actions { String::new() } else { col.label.clone() };
            let cls = [match col.align { "right" => "is-right", "center" => "is-center", _ => "" },
                       if col.primary { "is-primary" } else { "" },
                       if col.actions { "is-actions" } else { "" },
                       if col.muted { "is-muted" } else { "" },
                       if col.nowrap { "is-nowrap" } else { "" }]
                .into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            out += &format!("          <td data-label=\"{}\" class=\"{cls}\"", esc(&json!(label)));
            if col.sortable {
                let sv = match col.typ {
                    "date" => date_ms(row.get(col.key)).map_or(String::new(), |ms| ms.to_string()),
                    "money" | "num" => { let n = js_num(row.get(col.key)); num_str(if n.is_nan() || n == 0.0 { 0.0 } else { n }) }
                    _ => if present && !v.is_null() { text(&v) } else { String::new() },
                };
                out += &format!(" data-sort-value=\"{}\"", esc(&json!(sv)));
            }
            let cell = match col.typ {
                "html" => col.cells.as_ref().map_or(String::new(), |c| c[ri].clone()),
                "money" => money_html(&v, col.dir),
                "num" => esc_html_q(&json!(fmt_num(&v, 0))),
                "mono" => format!("<span class=\"u-mono\">{}</span>", esc_html_q(&v)),
                "trx" => if truthy(&v) {
                    format!("<button type=\"button\" class=\"ui-trx\" data-copy=\"{0}\"><span>{0}</span><i class=\"far fa-copy\" aria-hidden=\"true\"></i></button>", esc_html_q(&v))
                } else { "<span class=\"u-text-2\">—</span>".into() },
                "badge" => status_badge(&v, &status_label(&v, t)),
                "date" => if !truthy(&v) { "<span class=\"u-text-2\">—</span>".into() } else {
                    format!("<time datetime=\"{}\" data-reltime>{}</time>",
                        esc_html_q(&json!(iso_time(&v))), esc_html_q(&json!(rel_time(&v, t))))
                },
                _ => match &col.cells {
                    Some(c) => c[ri].clone(),
                    None => esc_html_q(&v),
                },
            };
            out += &format!(">{cell}</td>\n          ");
        }
        out += "        </tr>\n        ";
    }
    let empty = get(spec, "dtEmpty");
    out += &format!("      </tbody>\n    </table>\n  </div>\n  <div class=\"ui-table-empty{}\" data-ui-table-empty>\n    ",
        if rows.is_empty() { " is-shown" } else { "" });
    let or_null = |v: &Value| if truthy(v) { v.clone() } else { Value::Null };
    out += &inc(root, l, lang, stamp, "empty-state", json!({
        "emptyIcon": or_null(get(empty, "icon")), "emptyTitle": or_null(get(empty, "title")),
        "emptyText": or_null(get(empty, "text")), "emptyTone": Value::Null}));
    out += "\n  </div>\n  ";
    let pager = get(spec, "dtPager");
    let foot = get(spec, "dtFootHtml");
    if truthy(pager) || truthy(foot) {
        out += &format!("  <div class=\"ui-table-foot\">\n    <div>{}</div>\n    ", or(foot, ""));
        if truthy(pager) {
            out += &inc(root, l, lang, stamp, "pagination", json!({
                "pgPage": get(pager, "page"), "pgTotal": get(pager, "total"),
                "pgBase": get(pager, "base"), "pgQuery": get(pager, "query"), "pgParam": get(pager, "param")}));
        }
        out += "\n  </div>\n  ";
    }
    out += "</div>\n";
    out
}
/// intl.js Number#toLocaleString('en-US'|'bn-BD') (ভগ্নাংশ সর্বোচ্চ ৩ ঘর)
/// `v.toLocaleString()`, Number() ছাড়া: ডাটাবেসের টাকা লেখা হয়ে আসে, আর লেখা যেমন আছে তেমনই থাকে
fn as_shown(v: Option<&Value>, en: bool) -> String {
    v.and_then(Value::as_str).map_or_else(|| locale_num(v, en), String::from)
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
fn js_str(obj: &Value, k: &str) -> String {
    match obj.get(k) { None => "undefined".into(), Some(Value::Null) => "null".into(), Some(v) => text(v) }
}
/// intl.js new Date(v).toLocaleDateString('en-US'|'bn-BD') (UTC)
fn locale_day(v: Option<&Value>, en: bool) -> String {
    let s = locale_date(v, en);
    s.split(", ").next().unwrap_or(&s).to_string()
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
fn status_fallback(v: &Value) -> String { if v.is_null() || text(v).is_empty() { "unknown".into() } else { text(v) } }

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
/// JS parseInt(v, 10) || 1 (ডাকার জায়গায় Math.max(1, …))
fn parse_int(obj: &Value, k: &str) -> i64 {
    let s = js_str(obj, k);
    let s = s.trim_start();
    let (sign, s) = match s.strip_prefix('-') {
        Some(rest) => (-1i64, rest),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    let digits: String = s.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() { 1 } else { sign * digits.parse::<i64>().unwrap_or(i64::MAX) }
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
/// intl.js new Date(v).toLocaleString('en-GB') (UTC)
fn gb_datetime(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}, {h:02}:{min:02}:{sec:02}")
}
/// sms-health hWhen: en-GB, Asia/Dhaka, দিন-মাস-ঘণ্টা-মিনিট
/// en-GB তারিখ (দিন/মাস/বছর, দুই অঙ্ক)
fn gb_day(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, ..) = ymd_hms(ms);
    format!("{d:02}/{m:02}/{y}")
}
/// JS লেখার দৈর্ঘ্য (UTF-16 একক)
fn utf16_len(s: &str) -> usize { s.encode_utf16().count() }
/// JS slice(0, 120)
/// JS slice(0, n) UTF-16 এককে
fn slice_utf16(s: &str, n: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().take(n).collect();
    String::from_utf16_lossy(&units)
}
/// intl.js toLocaleString('en-US', { timeZone: 'Asia/Dhaka' })
fn us_dhaka(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (y, m, d, h, min, sec) = ymd_hms(ms + 6 * 3_600_000);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{m}/{d}/{y}, {h12}:{min:02}:{sec:02} {}", if h < 12 { "AM" } else { "PM" })
}
/// intl.js toLocaleDateString('en-US', { month: 'short', day: 'numeric' })
fn month_day(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (_, m, d, ..) = ymd_hms(ms);
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {d}", MONTHS[(m - 1) as usize])
}
/// intl.js toLocaleTimeString('en-GB')
fn gb_time(v: Option<&Value>) -> String {
    let Some(ms) = date_ms(v) else { return "Invalid Date".into() };
    let (_, _, _, h, min, sec) = ymd_hms(ms);
    format!("{h:02}:{min:02}:{sec:02}")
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
fn slice120(s: &str) -> String {
    let units: Vec<u16> = s.encode_utf16().take(120).collect();
    String::from_utf16_lossy(&units)
}
fn dhaka_when(v: &Value) -> String {
    if !truthy(v) { return "—".into(); }
    let Some(ms) = date_ms(Some(v)) else { return "Invalid Date".into() };
    let (_, m, d, h, min, _) = ymd_hms(ms + 6 * 3_600_000);
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"];
    format!("{d:02} {}, {h:02}:{min:02}", MONTHS[(m - 1) as usize])
}
fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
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
/// Math.max(lo, Math.min(hi, n)) — NaN হলে NaN-ই থাকে
fn clamp_js(n: f64, lo: f64, hi: f64) -> f64 {
    if n.is_nan() { n } else { n.min(hi).max(lo) }
}
/// sms-health hFill: t(key)-তে {নাম} বসানো, পরপর
fn fill(t: &impl Fn(&str) -> String, key: &str, vars: &Value) -> String {
    let mut s = t(key);
    if let Some(o) = vars.as_object() {
        for (k, v) in o { s = js_replace(&s, &format!("{{{k}}}"), &string_of(Some(v))); }
    }
    s
}
/// sms-health H_NAMES
fn provider_name(v: &Value) -> Option<&'static str> {
    match v.as_str() {
        Some("bkash") => Some("bKash"), Some("nagad") => Some("Nagad"),
        Some("rocket") => Some("Rocket"), Some("upay") => Some("Upay"),
        _ => None,
    }
}
/// cards walletLogo
fn wallet_logo(v: &Value) -> &'static str {
    let n = if truthy(v) { text(v).to_lowercase() } else { String::new() };
    for name in ["bkash", "nagad", "rocket", "upay"] {
        if n.contains(name) { return name; }
    }
    if n.contains("usdt") || n.contains("tether") { "usdt" } else { "" }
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
    render(root, "admin-layout", &merged(l, extra).to_string(), lang, stamp)
}
/// legacy-admins-এর নিজের esc(): " → &quot;, একক উদ্ধৃতি ছোঁয় না
/// escapeHtml (news-detail/role-edit): " → &quot;, ' → &#39;, null হলে খালি
fn esc_html_q(v: &Value) -> String {
    if v.is_null() { return String::new(); }
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}
fn esc_q(v: &Value) -> String {
    text(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
fn json_safe(v: Value) -> String {
    crate::admin_ui::call(&json!({"op": "jsonScriptSafe", "args": [v]})).as_str().unwrap_or("").to_string()
}

/// auth-shell include: মূল locals-এর ওপর include-এর মান বসিয়ে
fn auth_shell(root: &Path, l: &Value, lang: &str, stamp: &str, extra: Value) -> String {
    let mut inner = l.clone();
    if let (Some(o), Some(e)) = (inner.as_object_mut(), extra.as_object()) {
        for (k, v) in e { o.insert(k.clone(), v.clone()); }
    }
    render(root, "auth-shell", &inner.to_string(), lang, stamp)
}

const HEAD_TEMPLATE: &str = "<!DOCTYPE html>\n<html lang=\"\u{1}lang\u{2}\">\n<head>\n  <meta charset=\"UTF-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n  <title>\u{1}title\u{2}</title>\n\n  <link rel=\"stylesheet\" href=\"/css/fonts.css?v=\u{1}v\u{2}\">\n  <link rel=\"stylesheet\" href=\"/fonts/fontawesome/css/all.min.css?v=\u{1}v\u{2}\">\n  <link rel=\"stylesheet\" href=\"/css/style.css?v=\u{1}v\u{2}\">\n  <link rel=\"stylesheet\" href=\"/css/design-tokens.css?v=\u{1}v\u{2}\">\n  <!-- রেফারেন্স স্ক্রিনশট-ম্যাচিং ভিজ্যুয়াল লেয়ার (style.css-এর পরে লোড হয়) -->\n  <link rel=\"stylesheet\" href=\"/css/reference-theme.css?v=\u{1}v\u{2}\">\n  <link rel=\"stylesheet\" href=\"/css/brand.css?v=\u{1}v\u{2}\">\n  <!-- আধুনিক কনফার্ম মডাল (ui-hooks.js); লেবেল দুই ভাষায় -->\n  <link rel=\"stylesheet\" href=\"/css/ui-confirm.css?v=\u{1}v\u{2}\">\n  <meta name=\"ui-confirm-ok\" content=\"\u{1}ok\u{2}\">\n  <meta name=\"ui-confirm-cancel\" content=\"\u{1}cancel\u{2}\">\n  <!-- টুর্নামেন্ট শোকেস (সাজসজ্জার সেকশন) -->\n  <link rel=\"stylesheet\" href=\"/css/tournament-showcase.css?v=\u{1}v\u{2}\">\n  <!-- আধুনিক লাইট থিম — শুধু body.light-mode-এ কাজ করে, তাই সবার শেষে -->\n  <link rel=\"stylesheet\" href=\"/css/light-mode.css?v=\u{1}v\u{2}\">\n  <!-- \"Midnight Aurora Glass\" ডার্ক থিম — শুধু body:not(.light-mode)-এ কাজ করে -->\n  <link rel=\"stylesheet\" href=\"/css/dark-mode.css?v=\u{1}v\u{2}\">\n\n  <meta name=\"description\" content=\"\u{1}desc\u{2}\">\n  <meta name=\"keywords\" content=\"\u{1}kw\u{2}\">\n  <meta name=\"theme-color\" content=\"#10291D\">\n\n  <!-- Canonical — query-string/ট্র্যাকিং প্যারামিটারসহ URL যেন আলাদা পেজ হিসেবে ইনডেক্স না হয় -->\n  \n  \n\u{1}noindex\u{2}  <link rel=\"canonical\" href=\"\u{1}canon\u{2}\">\n\n  <!-- Open Graph / ফেসবুক-হোয়াটসঅ্যাপে শেয়ার করলে যেভাবে দেখাবে -->\n  <meta property=\"og:type\" content=\"website\">\n  <meta property=\"og:site_name\" content=\"Bet420\">\n  <meta property=\"og:title\" content=\"\u{1}title\u{2}\">\n  <meta property=\"og:description\" content=\"\u{1}desc\u{2}\">\n  <meta property=\"og:image\" content=\"\u{1}base\u{2}/images/brand/og-image.jpg\">\n  <meta property=\"og:image:width\" content=\"1200\">\n  <meta property=\"og:image:height\" content=\"630\">\n  <meta property=\"og:url\" content=\"\u{1}canon\u{2}\">\n  <meta property=\"og:locale\" content=\"\u{1}locale\u{2}\">\n\n  <!-- Twitter/X Card -->\n  <meta name=\"twitter:card\" content=\"summary_large_image\">\n  <meta name=\"twitter:title\" content=\"\u{1}title\u{2}\">\n  <meta name=\"twitter:description\" content=\"\u{1}desc\u{2}\">\n  <meta name=\"twitter:image\" content=\"\u{1}base\u{2}/images/brand/og-image.jpg\">\n\n  <!-- ফেভিকন -->\n  <link rel=\"icon\" type=\"image/x-icon\" href=\"/favicon.ico\">\n  <link rel=\"icon\" type=\"image/png\" sizes=\"192x192\" href=\"/icon-192.png?v=2\">\n  <link rel=\"icon\" type=\"image/png\" sizes=\"512x512\" href=\"/icon-512.png?v=2\">\n  <link rel=\"shortcut icon\" href=\"/favicon.ico\">\n\n  <!-- PWA -->\n  <link rel=\"manifest\" href=\"/manifest.json\">\n  <link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png?v=2\">\n  <meta name=\"apple-mobile-web-app-capable\" content=\"yes\">\n  <meta name=\"apple-mobile-web-app-status-bar-style\" content=\"black-translucent\">\n  <meta name=\"apple-mobile-web-app-title\" content=\"Bet420\">\n  <script src=\"/pwa.js?v=\u{1}v\u{2}\" defer></script>\n  <script src=\"/js/team-crest.js\" defer></script>\n  <style nonce=\"\u{1}nonce\u{2}\">\n    /* ==================== Bet420 Toast / Loading System ==================== */\n    #bet420-toast-root { position: fixed; top: 14px; left: 50%; transform: translateX(-50%); z-index: 99999; display: flex; flex-direction: column; gap: 10px; align-items: center; width: 100%; max-width: 440px; padding: 0 16px; pointer-events: none; }\n    .bet420-toast { pointer-events: auto; display: flex; align-items: center; gap: 10px; background: #131a17; border: 1px solid rgba(201,162,39,0.35); color: #fff; padding: 13px 16px; border-radius: 14px; font-size: 13.5px; font-weight: 600; box-shadow: 0 10px 28px rgba(0,0,0,0.4); width: 100%; cursor: pointer; animation: bet420ToastIn .3s ease forwards; }\n    .bet420-toast.success { border-color: #10b981; } .bet420-toast.success i { color: #10b981; }\n    .bet420-toast.error { border-color: #C83B3B; } .bet420-toast.error i { color: #e57373; }\n    .bet420-toast.info { border-color: var(--gold, #C9A227); } .bet420-toast.info i { color: var(--gold, #C9A227); }\n    .bet420-toast.leaving { animation: bet420ToastOut .25s ease forwards; }\n    .bet420-toast i { font-size: 16px; flex-shrink: 0; }\n    @keyframes bet420ToastIn { from { opacity: 0; transform: translateY(-16px) scale(.96); } to { opacity: 1; transform: translateY(0) scale(1); } }\n    @keyframes bet420ToastOut { to { opacity: 0; transform: translateY(-10px) scale(.96); } }\n    .bet420-spinner { width: 15px; height: 15px; border: 2.5px solid rgba(255,255,255,0.3); border-top-color: currentColor; border-radius: 50%; display: inline-block; vertical-align: -3px; margin-right: 6px; animation: bet420Spin .7s linear infinite; }\n    @keyframes bet420Spin { to { transform: rotate(360deg); } }\n    button:disabled { opacity: 0.75; cursor: not-allowed; }\n  </style>\n\n  <!-- ==================== CSRF টোকেন (Synchronizer Token Pattern) ====================\n       middleware/csrf.js প্রতিটা GET রিকোয়েস্টে res.locals.csrfToken সেট করে দেয়।\n       নিচের স্ক্রিপ্ট সব <form method=\"post\"> এ স্বয়ংক্রিয়ভাবে hidden _csrf ফিল্ড বসায় এবং\n       fetch/XHR দিয়ে পাঠানো POST/PUT/PATCH/DELETE-এ X-CSRF-Token হেডার যোগ করে — কোনো\n       আলাদা ফর্ম বা JS ফাইল ম্যানুয়ালি এডিট না করেই পুরো সাইটে CSRF টোকেন কভারেজ পাওয়া যায়। -->\n  <meta name=\"csrf-token\" content=\"\u{1}csrf\u{2}\">\n  <script src=\"/js/csrf-inject.js?v=\u{1}v\u{2}\"></script>\n  <script src=\"/js/ui-hooks.js\" defer></script>\n  <script src=\"/js/back-nav.js?v=\u{1}v\u{2}\" defer></script>\n  <!-- DB Live Casino: card/lobby launch overlay, error toasts; game-return-bar shows money still inside a game -->\n  <script src=\"/js/game-return-bar.js?v=\u{1}v\u{2}\" defer></script>\n  <script src=\"/js/db-live-launcher.js?v=\u{1}v\u{2}\" data-auth=\"\u{1}auth\u{2}\" defer></script>\n<script src=\"/js/db-gaming-return.js?v=\u{1}v\u{2}\" data-auth=\"\u{1}auth\u{2}\" defer></script>\n\u{1}user_scripts\u{2}</head>\n<body>\n<script src=\"/js/views/partials-head.js\"></script>\n\n<div id=\"bet420-toast-root\"></div>\n<script type=\"application/json\" id=\"partials-headConfig\">\u{1}flash_json\u{2}</script>\n\n\n";
const HEAD_USER_SCRIPTS: &str = "  <!-- মেম্বার সেন্টার আইকনের রিয়েল-টাইম ব্যাজ (রিওয়ার্ড সেন্টার/মিশন/ইনটারনাল মেসেজ +\n       প্রোফাইল আইকনের মাস্টার ব্যাজ) — সব পেজেই লোড হয় যাতে সাইটের যেকোনো জায়গা থেকে\n       নেভিগেট করলেও ব্যাজ আপ-টু-ডেট থাকে। -->\n  <script src=\"/socket.io/socket.io.js\"></script>\n  <script src=\"/js/socket-client.js\"></script>\n  <!-- স্থায়ী সেশন: নিঃশব্দে সেশন/রিফ্রেশ টোকেন নবায়ন (HttpOnly টোকেন JS-এ আসে না) -->\n  <script src=\"/js/session-keepalive.js?v=\u{1}v\u{2}\" defer></script>\n  <script src=\"/js/badges-realtime.js\" defer></script>\n  <script src=\"/js/reward-badges.js\" defer></script>\n";

const BOTTOM_NAV_TEMPLATE: &str = "<!-- views/partials/bottom-nav.ejs -->\n<!-- সাধারণ ইউজারদের জন্য ফিক্সড বটম নেভিগেশন বার — active/inactive-এ শুধু গোল্ড অ্যাকসেন্ট,\n     পুরো বার আর গোল্ড দিয়ে ভরাট করা হয় না (থিম টোকেন অনুসরণ করে, dark/light দুটোতেই)। -->\n<style nonce=\"\u{1}nonce\u{2}\">\n  .pub-bottom-nav {\n    position: fixed; left: 0; right: 0; bottom: 0; z-index: 900;\n    max-width: 480px; margin: 0 auto;\n    display: flex; align-items: stretch;\n    background: var(--bg-nav);\n    backdrop-filter: blur(15px);\n    -webkit-backdrop-filter: blur(15px);\n    border-top: 1px solid var(--border-glass);\n    padding-bottom: env(safe-area-inset-bottom, 0px);\n    box-shadow: 0 -4px 18px rgba(0,0,0,0.25);\n  }\n  .pub-nav-item {\n    flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center;\n    gap: 2px; padding: 6px 4px 5px; margin: 5px 2px; color: var(--text-muted); text-decoration: none;\n    font-size: 9.5px; font-weight: 700; position: relative; transition: background .2s, color .2s;\n    min-width: 0; /* flex আইটেম যেন কনটেন্টের চেয়ে ছোট হতে পারে — ৩২০px-এ ওভারফ্লো ঠেকায় */\n  }\n  .pub-nav-item span:not(.pub-active-bar):not(.pub-promo-circle):not(.pub-nav-dot) {\n    max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;\n  }\n  @media (max-width: 359px) {\n    .pub-nav-item { font-size: 8.5px; padding: 6px 2px 5px; margin: 5px 1px; }\n    .pub-nav-item i { font-size: 14px; }\n  }\n  /* আইটেমগুলোর মাঝে পাতলা ডিভাইডার লাইন (অ্যাক্টিভ/প্রোমোর পাশে বাদে) */\n  .pub-nav-item:not(:first-child)::after {\n    content: ''; position: absolute; left: -2px; top: 20%; bottom: 20%; width: 1px;\n    background: var(--border-glass);\n  }\n  .pub-nav-item.active::after,\n  .pub-nav-item.active + .pub-nav-item::after,\n  .pub-nav-promo::after,\n  .pub-nav-promo + .pub-nav-item::after { display: none; }\n\n  .pub-nav-item i {\n    font-size: 15px; transition: filter .2s, transform .2s;\n  }\n  .pub-nav-item.active {\n    color: var(--text-accent);\n  }\n  .pub-nav-item.active i {\n    filter: drop-shadow(0 0 6px var(--primary-glow));\n  }\n  /* অ্যাক্টিভ ট্যাব — সফট-গোল্ড হাইলাইটেড কার্ড (প্রোমো বাদে, ওর নিজস্ব গ্লো সার্কেল আছে) */\n  .pub-nav-item.active:not(.pub-nav-promo)::before {\n    content: ''; position: absolute; inset: 0; margin: -5px 2px;\n    background: var(--gold-soft);\n    border-radius: 12px; z-index: -1;\n  }\n  /* অ্যাক্টিভ ট্যাবের নিচে ছোট হোম-ইন্ডিকেটর বার */\n  .pub-nav-item.active:not(.pub-nav-promo) .pub-active-bar {\n    position: absolute; bottom: 4px; left: 50%; transform: translateX(-50%);\n    width: 22px; height: 3px; border-radius: 3px;\n    background: var(--grad-gold); box-shadow: 0 0 6px var(--primary-glow);\n  }\n  .pub-nav-item:not(.pub-nav-promo):active { background: var(--bg-glass); border-radius: 12px; }\n\n  /* মাঝের \"প্রমোশন\" আইকন — কমপ্যাক্ট গোল্ড FAB, ডার্ক আইকন (স্পেক অনুযায়ী) */\n  .pub-nav-promo { padding-top: 0; }\n  .pub-promo-circle {\n    width: 42px; height: 42px; border-radius: 50%;\n    background: var(--grad-gold);\n    display: flex; align-items: center; justify-content: center;\n    margin-top: -11px; position: relative;\n    box-shadow: 0 0 0 3px var(--bg-nav), 0 0 16px var(--primary-glow), 0 4px 10px rgba(0,0,0,0.3);\n  }\n  .pub-promo-circle i { color: var(--text-inverse); font-size: 18px; }\n  .pub-nav-promo span { margin-top: 1px; }\n\n  /* ছোট রেড নোটিফিকেশন ডট (প্রমোশনে — কোনো সংখ্যা নেই); pub-reward-count: প্রোফাইলে ক্লেমযোগ্য বোনাসের সংখ্যা */\n  .pub-nav-item .pub-reward-count {\n    position: absolute; top: 0; left: calc(50% + 4px); min-width: 20px; height: 20px; padding: 0 5px; max-width: none; box-sizing: border-box;\n    border-radius: 10px; background: #e5262f; color: #fff !important; -webkit-text-fill-color: #fff !important; font-size: 12px; font-weight: 800;\n    line-height: 20px; text-align: center; box-shadow: 0 0 0 2px var(--bg-nav), 0 2px 6px rgba(229,38,47,.5);\n  }\n  .pub-nav-dot {\n    position: absolute; top: -2px; right: -2px; width: 12px; height: 12px;\n    background: var(--red); border-radius: 50%; border: 2px solid var(--bg-nav);\n    box-shadow: 0 0 6px rgba(200,59,59,0.6);\n  }\n  /* সেবা আইকনে ডট — লাইভ চ্যাটে নতুন উত্তর এলে জ্বলে ওঠে; public/js/badges-realtime.js নিয়ন্ত্রণ করে। */\n  .pub-nav-item .pub-master-dot {\n    position: absolute; top: 2px; right: 18%; width: 9px; height: 9px;\n    background: var(--red); border-radius: 50%; border: 2px solid var(--bg-nav);\n    box-shadow: 0 0 6px rgba(200,59,59,0.6);\n  }\n</style>\n\n<nav class=\"pub-bottom-nav\" id=\"pubBottomNav\">\n  <a href=\"/\" class=\"pub-nav-item \u{1}active_home\u{2}\">\n    <i class=\"fas fa-house\"></i>\n    <span>\u{1}t_nav_home\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n  \n  \n\u{1}mid\u{2}  \n  <a href=\"/profile\" class=\"pub-nav-item \u{1}active_profile\u{2}\">\n    <i class=\"fas fa-circle-user\"></i>\n    \n    \u{1}reward\u{2}<span>\u{1}t_nav_profile\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n</nav>\n\n";
const BOTTOM_NAV_AGENT: &str = "  <a href=\"/games\" class=\"pub-nav-item \u{1}active_games\u{2}\">\n    <i class=\"fas fa-dice\"></i>\n    <span>\u{1}t_menu_casino\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n  <a href=\"/matches\" class=\"pub-nav-item \u{1}active_matches\u{2}\">\n    <i class=\"fas fa-futbol\"></i>\n    <span>\u{1}t_menu_sports\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n  <a href=\"/my-bets\" class=\"pub-nav-item \u{1}active_my-bets\u{2}\">\n    <i class=\"fas fa-receipt\"></i>\n    <span>\u{1}t_my_bets\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n";
const BOTTOM_NAV_NORMAL: &str = "  <a href=\"/extra/invitation\" class=\"pub-nav-item \u{1}active_invitation\u{2}\">\n    <i class=\"fas fa-handshake\"></i>\n    <span>\u{1}t_nav_invite\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n  <a href=\"/promotions\" class=\"pub-nav-item pub-nav-promo \u{1}active_promotion\u{2}\">\n    <span class=\"pub-promo-circle\">\n      <i class=\"fas fa-gift\"></i>\n      <span class=\"pub-nav-dot\"></span>\n    </span>\n    <span>\u{1}t_nav_promotions\u{2}</span>\n  </a>\n  <a href=\"/chat\" class=\"pub-nav-item \u{1}active_chat\u{2}\">\n    <i class=\"fas fa-headset\"></i>\n    <span class=\"pub-master-dot\" data-badge=\"message-dot\" style=\"display:none;\"></span>\n    <span>\u{1}t_nav_support\u{2}</span>\n    <span class=\"pub-active-bar\"></span>\n  </a>\n";

#[cfg(test)]
mod tests {
    use super::*;
    fn r(name: &str, locals: Value) -> String { render(Path::new("/nonexistent"), name, &locals.to_string(), "bn", "") }
    #[test]
    fn parity_flash() {
        assert_eq!(r("flash", json!({})), "\n\n");
        assert_eq!(r("flash", json!({"success":["<ok>"],"error":["bad"]})),
            "\n  <div class=\"alert alert-success\">✅ &lt;ok&gt;</div>\n\n\n  <div class=\"alert alert-error\">❌ bad</div>\n\n");
        assert_eq!(r("agent-flash", json!({"success":["a","b"],"error":[]})),
            "<div class=\"ui-alert ui-alert--success\" role=\"status\"><span>a</span></div><div class=\"ui-alert ui-alert--success\" role=\"status\"><span>b</span></div>\n\n");
    }
    #[test]
    fn parity_ui_partials() {
        assert_eq!(r("status-dot", json!({})), "<span class=\"ui-dot ui-dot--unknown\"></span>\n");
        assert_eq!(r("status-dot", json!({"dotState":"ok","dotLabel":"<x>"})), "<span class=\"ui-dot ui-dot--ok\">&lt;x&gt;</span>\n");
        assert_eq!(r("trx", json!({})), "<span class=\"u-text-2\">—</span>\n");
        assert!(r("trx", json!({"trxValue":"A\"B"})).contains("data-copy=\"A&#34;B\""));
        assert!(r("money", json!({"moneyAmount":100,"moneyDir":"in"})).contains("ui-money--in"));
        assert_eq!(r("badge", json!({"badgeStatus":"pending","badgeLabel":"<p>"})).contains("&lt;p&gt;"), true);
        assert!(r("badge", json!({"badgeStatus":"approved"})).contains("ui-badge--success"));
        assert!(r("empty-state", json!({"emptyText":false})).contains("ui-empty__title"));
        assert!(!r("empty-state", json!({"emptyText":false})).contains("ui-empty__text"));
        assert!(r("card", json!({"cardTitle":"T","cardBody":"<b>x</b>"})).contains("<div class=\"ui-card__body\"><b>x</b></div>"));
        assert_eq!(r("reward-modal-assets", json!({"isAgentUser":true})), "");
        assert!(r("profile-modal-assets", json!({})).contains("pm-labels"));
        assert!(r("tabs", json!({"tabsList":[{"href":"/a","label":"A"}]})).is_empty());
        assert!(r("tabs", json!({"tabsList":[{"href":"/a","label":"A","active":true},{"href":"/b","label":"B"}]})).contains("aria-current"));
        assert!(r("button", json!({"btnLabel":"<Go>","btnVariant":"primary"})).contains("&lt;Go&gt;"));
        assert!(r("page-header", json!({"phTitle":"T","phActions":[{"btnLabel":"Add","btnHref":"/x"}]})).contains("href=\"/x\""));
        assert!(r("captcha-field", json!({"captcha":{"question":"2+2?"}})).contains("2+2?"));
        assert!(r("maintenance", json!({"siteName":"Bet420","cspNonce":"n"})).contains("Bet420"));
        assert_eq!(r("sparkline", json!({"sparkPoints":[1]})), "");
        assert!(r("home-game-card", json!({"g":{"name":"<G>","provider":"a b","provider_game_id":"1/2","fallback_art":"/f.png"}})).contains("/games/launch/a%20b/1%2F2"));
        assert!(r("feedback", json!({"csrfToken":"x"})).contains("value=\"x\""));
        assert_eq!(r("reward-fab", json!({"isAgentUser":true})), "");
        assert!(name_for_path("/app/views/partials/flash.ejs").is_some());
        assert!(name_for_path("/app/views/partials/navbar.ejs").is_some());
    }
    #[test]
    fn parity_profile_modals() {
        assert_eq!(r("claim-center", json!({})),
            "\n<div class=\"pm-frag\" data-pm-title=\"🎁 cc_title\">\n  <ul class=\"pm-list\">\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\">🥚</span>\n      <span class=\"pm-item-main\">cc_egg_name<small>cc_prize cc_egg_desc</small></span>\n      <button type=\"button\" class=\"pm-btn pm-btn-gold\" data-reward-modal=\"egg\">cc_claim</button>\n    </li>\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\">🧧</span>\n      <span class=\"pm-item-main\">cc_red_name<small>cc_prize cc_red_desc</small></span>\n      <button type=\"button\" class=\"pm-btn pm-btn-gold\" data-reward-modal=\"red\">cc_claim</button>\n    </li>\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\">🎡</span>\n      <span class=\"pm-item-main\">cc_wheel_name<small>cc_prize cc_wheel_desc</small></span>\n      <button type=\"button\" class=\"pm-btn pm-btn-gold\" data-reward-modal=\"wheel\">cc_claim</button>\n    </li>\n    \n  </ul>\n</div>\n");
        assert_eq!(r("security-devices", json!({"csrfToken":"a\"b"})),
            "\n<div class=\"pm-frag\" data-pm-title=\"📱 logout_all_other_devices\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secdev\" action=\"/profile/devices/logout-all-others\" method=\"POST\" data-confirm=\"logout_all_confirm\" data-pm-form data-pm-reload=\"security-devices\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"a&#34;b\">\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">logout_all_other_devices</button>\n  </form>\n</div>\n");
        let b = r("badges", json!({"badges":[
            {"code":"first_bet","icon":"🎯","name":"<N>","desc":"D","reward":20,"earned":true},
            {"code":"bet_50","icon":"🎲","name":"N2","desc":"D2","reward":100,"earned":false}]}));
        assert!(b.starts_with("\n<div class=\"pm-frag\" data-pm-title=\"🏆 bdg_title\">"), "{b}");
        assert!(b.contains("<div class=\"pm-hero-num\">1 / 2</div>"), "{b}");
        assert!(b.contains("<div class=\"pm-badge pm-on\">\n      <div class=\"pm-badge-ico\">🎯</div>\n      <div class=\"pm-badge-nm\">&lt;N&gt;</div>"), "{b}");
        assert!(b.contains("<span class=\"pm-chip pm-chip-green\">✅ badge_earned (+20)</span>\n      \n    </div>"), "{b}");
        assert!(b.contains("<div class=\"pm-badge\">\n      <div class=\"pm-badge-ico pm-gray\">🎲</div>"), "{b}");
        assert!(b.contains("<span class=\"pm-chip\">🔒 +100 taka</span>\n    </div>\n    \n  </div>"), "{b}");
        assert!(r("badges", json!({"lang":"en","badges":[{"code":"first_bet","icon":"🎯","name":"N","desc":"D","reward":20,"earned":true}]}))
            .contains("<div class=\"pm-badge-nm\">bdg_n_first_bet</div>"));
        assert!(r("badges", json!({})).contains("<div class=\"pm-hero-num\">0 / 0</div>"));
        let p = r("security-password", json!({"csrfToken":"x"}));
        assert!(p.starts_with("\n<div class=\"pm-frag\" data-pm-title=\"🔒 change_password_title\">"), "{p}");
        assert!(p.contains("action=\"/profile/change-password\"") && p.contains("name=\"currentPassword\"")
            && p.contains("name=\"newPassword\"") && p.contains("name=\"confirmPassword\"") && p.ends_with("</div>\n"), "{p}");
        let lh = r("login-history", json!({"page":2,"hasMore":true,"logins":[
            {"deviceType":"Mobile","browser":"<Chrome>","os":"Android","ip":"1.2.3.4","location":"Dhaka","created_at":"2026-12-30T02:40:56.000Z","is_new_device":true},
            {"deviceType":"Tablet","browser":"Safari","os":"iOS","ip":"5.6.7.8","created_at":"2026-01-02T15:04:05.000Z"}]}));
        assert!(lh.contains("<i class=\"fas fa-mobile-screen\""), "{lh}");
        assert!(lh.contains("&lt;Chrome&gt; · Android\n        <small>1.2.3.4 · Dhaka</small>\n        <small>৩০/১২/২০২৬, ২:৪০:৫৬ AM</small>"), "{lh}");
        assert!(lh.contains("<span class=\"pm-chip pm-chip-gold\">new_device_badge</span>\n    </li>"), "{lh}");
        assert!(lh.contains("<i class=\"fas fa-tablet-screen-button\"") && lh.contains("<small>5.6.7.8</small>"), "{lh}");
        assert!(lh.contains("href=\"/profile/modal/login-history?page=1\"") && lh.contains("href=\"/profile/modal/login-history?page=3\""), "{lh}");
        let en = r("login-history", json!({"lang":"en","page":1,"hasMore":false,"logins":[
            {"browser":"Chrome","os":"Windows","ip":"1.1.1.1","created_at":"2026-12-30T15:04:05.000Z"}]}));
        assert!(en.contains("<i class=\"fas fa-desktop\"") && en.contains("<small>12/30/2026, 3:04:05 PM</small>"), "{en}");
        assert!(!en.contains("pm-pager"), "{en}");
        assert_eq!(r("login-history", json!({"page":1,"hasMore":false,"logins":[]})),
            "\n<div class=\"pm-frag\" data-pm-title=\"🔐 login_history_title\">\n  <p class=\"pm-empty\">no_login_history</p>\n  \n</div>\n");
        let sp = r("security-personal", json!({"csrfToken":"x","user":{"username":"u<1>","email":"e@x","full_name":null,"phone":"01"}}));
        assert!(sp.starts_with("<div class=\"pm-frag\" data-pm-title=\"🪪 sec_personal_info_title\">"), "{sp}");
        assert!(sp.contains("value=\"u&lt;1&gt;\" disabled") && sp.contains("name=\"full_name\" value=\"\"")
            && sp.contains("name=\"phone\" value=\"01\"") && sp.contains("name=\"current_password\""), "{sp}");
        let pin = r("security-pin-create", json!({"csrfToken":"x"}));
        assert!(pin.starts_with("\n<div class=\"pm-frag\" data-pm-title=\"🔐 create_pin_btn\">"), "{pin}");
        assert!(pin.contains("action=\"/profile/withdraw-pin/create\"") && pin.contains("pattern=\"\\d{6}\"")
            && pin.contains("name=\"confirmPin\"") && pin.contains("data-pin-submit"), "{pin}");
        assert_eq!(r("vip-scratch-cards", json!({})), "\n\n\n");
        assert_eq!(r("vip-scratch-cards", json!({"cards":[]})), "\n\n\n");
        let v = r("vip-scratch-cards", json!({"cards":[
            {"id":7,"claimed":false,"level_name":"","to_level":3},
            {"id":8,"claimed":true,"level_name":"Gold","to_level":4,"amount":100000}]}));
        assert!(v.starts_with("\n\n\n<section class=\"vsc-wrap\" aria-label=\"vip_gift_cards\"\n  data-vsc-hint=\"vip_card_scratch_hint\""), "{v}");
        assert!(v.contains("<div class=\"vsc-card\" data-vsc-id=\"7\">") && v.contains("<span class=\"vsc-amt\"></span>")
            && v.contains("VIP 3 — upgrade_bonus") && v.contains("<canvas class=\"vsc-cover\""), "{v}");
        assert!(v.contains("<div class=\"vsc-card vsc-done\" data-vsc-id=\"8\">") && v.contains("<span class=\"vsc-amt\">৳১,০০,০০০</span>")
            && v.contains("VIP Gold — vip_card_won"), "{v}");
        assert!(v.ends_with("\n  </div>\n</section>\n\n"), "{v}");
        let ve = r("vip-scratch-cards", json!({"lang":"en","cards":[{"id":1,"claimed":true,"to_level":2,"amount":1234.5}]}));
        assert!(ve.contains("<span class=\"vsc-amt\">৳1,234.5</span>"), "{ve}");
        for p in ["profile/modals/claim-center", "profile/modals/security-devices", "profile/modals/badges",
                  "profile/modals/security-password", "profile/modals/login-history", "profile/modals/security-personal",
                  "profile/modals/security-pin-create", "partials/vip-scratch-cards"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }


    #[test]
    fn parity_batch2() {
        assert_eq!(r("transactions", json!({})),
            "\n\n\n<div class=\"pm-frag\" data-pm-title=\"💳 txn_title\">\n  \n    <p class=\"pm-empty\">txn_none</p>\n  \n</div>\n");
        assert_eq!(r("transactions", json!({"loadError":true,"transactions":[{"type":"bet","amount":1}]})),
            "\n\n\n<div class=\"pm-frag\" data-pm-title=\"💳 txn_title\">\n  \n    <p class=\"pm-error\">common_history_load_failed</p>\n  \n</div>\n");
        let tx = r("transactions", json!({"transactions":[
            {"type":"deposit","description":"<b>D</b>","amount":"1234567.891","created_at":"2026-01-02T15:04:05.000Z"},
            {"type":"withdraw","description":"","amount":-500,"created_at":"2025-12-31T00:00:00.000Z"},
            {"type":"bet","description":null,"amount":"0","created_at":"bad"}]}));
        assert!(tx.contains("data-pm-row=\"{&#34;title&#34;:&#34;&lt;b&gt;D&lt;/b&gt;&#34;,&#34;tone&#34;:&#34;won&#34;,&#34;rows&#34;:[[&#34;type&#34;,&#34;deposit&#34;],[&#34;description&#34;,&#34;&lt;b&gt;D&lt;/b&gt;&#34;],[&#34;amount&#34;,&#34;+১২,৩৪,৫৬৭.৮৯১&#34;],[&#34;date&#34;,&#34;২/১/২০২৬, ৩:০৪:০৫ PM&#34;]]}\""), "{tx}");
        assert!(tx.contains("<span class=\"pm-item-main\">&lt;b&gt;D&lt;/b&gt;<small>২/১/২০২৬</small></span>"), "{tx}");
        assert!(tx.contains("<span class=\"pm-chip pm-chip-green\">+১২,৩৪,৫৬৭.৮৯১</span>"), "{tx}");
        assert!(tx.contains("💸") && tx.contains("<span class=\"pm-chip\">-৫০০</span>"), "{tx}");
        assert!(tx.contains("🎲") && tx.contains("<small>Invalid Date</small>") && tx.contains("<span class=\"pm-chip\">০</span>"), "{tx}");
        assert!(tx.ends_with("<a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/transactions\">view_all →</a>\n  \n</div>\n"), "{tx}");
        let en = r("transactions", json!({"lang":"en","transactions":[
            {"type":"lucky_wheel","amount":20.5,"created_at":"2026-06-06T12:30:59.000Z"}]}));
        assert!(en.contains("🎡") && en.contains("<span class=\"pm-chip pm-chip-green\">+20.5</span>")
            && en.contains("<small>6/6/2026</small>"), "{en}");
        let am = r("account-menu", json!({"menuId":"admTopMenu","lang":"bn","user":{"username":"<Admin>"}}));
        assert!(am.starts_with("<div class=\"ui-menu\" id=\"admTopMenu\" role=\"menu\" aria-label=\"ash_account_menu\">\n  <p class=\"ui-menu__label\">&lt;Admin&gt;</p>"), "{am}");
        assert!(am.contains("<a href=\"/lang/bn\" class=\"is-active\" aria-current=\"true\" lang=\"bn\">als_bengali</a>"), "{am}");
        assert!(am.contains("<a href=\"/lang/en\" class=\"\" lang=\"en\">English</a>"), "{am}");
        assert!(am.ends_with("data-confirm=\"admin_logout_confirm_body\" data-confirm-danger data-confirm-ok=\"admin_logout_confirm_button\"><i class=\"fas fa-arrow-right-from-bracket\" aria-hidden=\"true\"></i><span>admin_ui_logout</span></a>\n</div>\n"), "{am}");
        let am_en = r("account-menu", json!({"menuId":"m2","lang":"en"}));
        assert!(am_en.contains("<p class=\"ui-menu__label\">Admin</p>"), "{am_en}");
        assert!(am_en.contains("<a href=\"/lang/en\" class=\"is-active\" aria-current=\"true\" lang=\"en\">English</a>"), "{am_en}");
        let sh = r("share", json!({"baseUrl":"https://bet420.net","user":{"referral_code":"A B&C"},
            "share":{"bonus":50,"claimed":true},"csrfToken":"tok"}));
        assert!(sh.starts_with("\n<div class=\"pm-frag\" data-pm-title=\"📤 shr_title\">"), "{sh}");
        assert!(!sh.contains("pm-error"), "{sh}");
        assert!(sh.contains("href=\"https://wa.me/?text=shr_message%20https%3A%2F%2Fbet420.net%2Fregister%3Fref%3DA%20B%26C\""), "{sh}");
        assert!(sh.contains("data-pm-copy=\"https://bet420.net/register?ref=A B&amp;C\""), "{sh}");
        assert!(sh.contains("<strong>50 taka</strong>share_daily_tail"), "{sh}");
        assert!(sh.ends_with("  \n  <div class=\"pm-note-card\"><strong>✅ shr_claimed</strong><div>shr_come_back</div></div>\n  \n</div>\n"), "{sh}");
        let sh2 = r("share", json!({"baseUrl":"https://x","user":null,"share":null}));
        assert!(sh2.contains("  <p class=\"pm-error\">common_stats_load_failed</p>\n"), "{sh2}");
        assert!(sh2.contains("<strong>20 taka</strong>"), "{sh2}");
        assert!(sh2.contains("action=\"/profile/share/claim\"") && sh2.contains("value=\"\"")
            && sh2.contains("🎁 prof_share share_claim_bonus (20 taka)"), "{sh2}");
        let sup = r("support", json!({}));
        assert!(sup.starts_with("<div class=\"pm-frag\" data-pm-title=\"🎧 support_center\">"), "{sup}");
        assert!(sup.contains("href=\"/profile/feedback\" data-pm=\"feedback\""), "{sup}");
        assert!(sup.contains("  </ul>\n  \n  \n  <h3 class=\"pm-h\"><i class=\"fas fa-circle-info\""), "{sup}");
        assert!(!sup.contains("fa-bullhorn"), "{sup}");
        let sup2 = r("support", json!({"communityLinks":{"telegram":"https://t.me/x?a=1&b=2"}}));
        assert!(sup2.contains("fa-bullhorn") && sup2.contains("href=\"https://t.me/x?a=1&amp;b=2\""), "{sup2}");
        assert!(sup2.contains("</li>\n    \n    \n  </ul>\n  \n  <h3 class=\"pm-h\"><i class=\"fas fa-circle-info\""), "{sup2}");
        assert!(!sup2.contains("pm-ico-facebook"), "{sup2}");
        let bn = r("admin-bottom-nav", json!({"adminCur":{"group":{"id":"payments"}}}));
        assert!(bn.starts_with("<nav class=\"admin-bottom-nav\" id=\"adminBottomNav\" aria-label=\"admin_bn_label\">"), "{bn}");
        assert!(bn.contains("<a href=\"/payment/admin/payments\" class=\"is-active\" aria-current=\"page\">"), "{bn}");
        assert!(bn.contains("<a href=\"/admin\" class=\"\">"), "{bn}");
        assert!(bn.ends_with("<span>admin_bn_more</span></a>\n</nav>\n"), "{bn}");
        assert!(!r("admin-bottom-nav", json!({})).contains("is-active"));
        let lo = r("logout-confirm", json!({"csrfToken":"c<","assetVersion":"v9"}));
        assert!(lo.starts_with("<!DOCTYPE html>\n<html lang=\"bn\">"), "{lo}");
        assert!(lo.contains("<meta name=\"csrf-token\" content=\"c&lt;\">")
            && lo.contains("href=\"/css/tailwind.css?v=v9\"")
            && lo.contains("action=\"/logout\"") && lo.ends_with("</html>\n"), "{lo}");
        assert!(r("logout-confirm", json!({"lang":"en"})).contains("<html lang=\"en\">"));
        assert!(r("logout-confirm", json!({})).contains("href=\"/css/tailwind.css?v=dev\""));
        let cs = r("csrf", json!({"cspNonce":"n\"1"}));
        assert!(cs.contains("<title>csrf_invalid_token - Bet420</title>"), "{cs}");
        assert!(cs.contains("<style nonce=\"n&#34;1\">") && cs.contains("max-width:400px")
            && cs.contains("<div class=\"error-icon\">🚫</div>")
            && cs.contains("src=\"/js/views/errors-csrf.js\""), "{cs}");
        assert!(r("csrf", json!({"siteName":"Bet<420","assetVersion":"v9","cspNonce":"n"}))
            .contains("<title>csrf_invalid_token - Bet&lt;420</title>"));
        let er = r("error", json!({"siteName":"Bet420","message":"Oops <x>","requestId":"req-1"}));
        assert!(er.starts_with("\n<!DOCTYPE html>"), "{er}");
        assert!(er.contains("<p>Oops &lt;x&gt;</p>\n   <p class=\"req-id\">error_request_id: req-1</p>\n"), "{er}");
        assert!(er.contains("max-width:380px") && er.contains("<style nonce=\"\">"), "{er}");
        let er2 = r("error", json!({"siteName":"Bet420","message":null,"requestId":""}));
        assert!(er2.contains("<p>server_error</p>\n   \n"), "{er2}");
        assert!(!er2.contains("req-id\">"), "{er2}");
        for p in ["profile/modals/transactions", "admin/partials/account-menu", "profile/modals/share",
                  "logout-confirm", "errors/csrf", "profile/modals/support", "admin/partials/bottom-nav", "error"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
        assert!(name_for_path("/app/views/partials/navbar.ejs").is_some());
    }
    #[test]
    fn parity_security_modal_stats_history_streak_pagination() {
        assert_eq!(r("security-card-add", json!({"csrfToken":"x\"<"})),
            "\n<div class=\"pm-frag\" data-pm-title=\"💳 add_new_card\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-cardadd\" action=\"/profile/add-bank-card\" method=\"POST\" data-pm-form data-pm-reload=\"security-card-add\">\n    <input type=\"hidden\" name=\"_csrf\" value=\"x&#34;&lt;\">\n    <input type=\"hidden\" name=\"wallet_kind\" value=\"ewallet\">\n    <label class=\"pm-label\">select_payment_method\n      <select class=\"pm-input\" name=\"bank_name\" required>\n        <option value=\"\">select_payment_method</option>\n        <option value=\"bKash\">bKash</option>\n        <option value=\"Nagad\">Nagad</option>\n        <option value=\"Rocket\">Rocket</option>\n        <option value=\"Bank Account\">ui_local_bank</option>\n      </select>\n    </label>\n    <label class=\"pm-label\">cw_account_label\n      <input class=\"pm-input\" type=\"text\" name=\"account_number\" placeholder=\"account_number_placeholder_alt\" required>\n    </label>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">add_card_btn</button>\n  </form>\n</div>\n");
        assert_eq!(r("security-pin-reset", json!({"csrfToken":"tok"})),
            "\n<div class=\"pm-frag\" data-pm-title=\"🔐 reset_pin_btn\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secpass\" action=\"/profile/withdraw-pin/reset\" method=\"POST\" data-pm-form data-pm-reload=\"security-pin-reset\" data-pin-submit>\n    <input type=\"hidden\" name=\"_csrf\" value=\"tok\">\n    <label class=\"pm-label\">account_password\n      <input class=\"pm-input\" type=\"password\" name=\"accountPassword\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">new_pin\n      <input class=\"pm-input\" type=\"password\" name=\"newPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">confirm_new_pin\n      <input class=\"pm-input\" type=\"password\" name=\"confirmNewPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <p class=\"pm-sub\">pin_rules_hint</p>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide pin-submit-btn\">reset_pin_btn</button>\n  </form>\n</div>\n");
        assert_eq!(r("security-pin-change", json!({})),
            "\n<div class=\"pm-frag\" data-pm-title=\"🔐 change_pin_btn\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  <form class=\"pm-form pm-secpass\" action=\"/profile/withdraw-pin/change\" method=\"POST\" data-pm-form data-pm-reload=\"security-pin-change\" data-pin-submit>\n    <input type=\"hidden\" name=\"_csrf\" value=\"\">\n    <label class=\"pm-label\">current_pin\n      <input class=\"pm-input\" type=\"password\" name=\"currentPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">new_pin\n      <input class=\"pm-input\" type=\"password\" name=\"newPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <label class=\"pm-label\">confirm_new_pin\n      <input class=\"pm-input\" type=\"password\" name=\"confirmNewPin\" inputmode=\"numeric\" pattern=\"\\d{6}\" maxlength=\"6\" minlength=\"6\" required autocomplete=\"off\">\n    </label>\n    <p class=\"pm-sub\">pin_rules_hint</p>\n    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide pin-submit-btn\">change_pin_btn</button>\n  </form>\n</div>\n");
        assert_eq!(r("modal", json!({"modalId":"m1","modalTitle":"<T>","modalText":"txt","modalIcon":"fa-gift","modalTone":"danger","modalWide":true,"modalBody":"<b>B</b>","modalFoot":"<i>F</i>"})),
            "<div class=\"ui-modal-overlay\" id=\"m1\" data-ui-modal hidden>\n  <div class=\"ui-modal ui-modal--wide\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"m1-title\">\n    <div class=\"ui-modal__head\">\n      <span class=\"ui-modal__icon ui-modal__icon--danger\" aria-hidden=\"true\"><i class=\"fas fa-gift\"></i></span>\n      <div class=\"u-grow\"><h2 class=\"ui-modal__title\" id=\"m1-title\">&lt;T&gt;</h2><p class=\"ui-modal__text\">txt</p></div>\n      <button type=\"button\" class=\"ui-modal__close\" data-ui-modal-close aria-label=\"aui_close\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n    </div>\n    <div class=\"ui-modal__body\"><b>B</b></div>\n    <div class=\"ui-modal__foot\"><i>F</i></div>\n  </div>\n</div>\n");
        assert_eq!(r("modal", json!({"modalId":"m2","modalTitle":"T"})),
            "<div class=\"ui-modal-overlay\" id=\"m2\" data-ui-modal hidden>\n  <div class=\"ui-modal\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"m2-title\">\n    <div class=\"ui-modal__head\">\n      \n      <div class=\"u-grow\"><h2 class=\"ui-modal__title\" id=\"m2-title\">T</h2></div>\n      <button type=\"button\" class=\"ui-modal__close\" data-ui-modal-close aria-label=\"aui_close\"><i class=\"fas fa-xmark\" aria-hidden=\"true\"></i></button>\n    </div>\n    <div class=\"ui-modal__body\"></div>\n    \n  </div>\n</div>\n");
        assert_eq!(r("stats", json!({"stats":{"won":3,"lost":1,"total":1234567,"pending":2,"total_staked":12345.6789,"total_won_amount":999,"net_profit":-1234.5}})),
            "\n\n<div class=\"pm-frag\" data-pm-title=\"📊 st_title\">\n  \n    \n    <div class=\"pm-hero\">\n      <div class=\"pm-hero-ico\" aria-hidden=\"true\">📊</div>\n      <div class=\"pm-hero-lbl\">st_win_rate</div>\n      <div class=\"pm-hero-num\">75%</div>\n      <div class=\"pm-hero-sub\">st_win_loss: 3 / 1</div>\n    </div>\n    <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"75\"><i data-pm-w=\"75\"></i></div>\n    <dl class=\"pm-kv\">\n      <div><dt>st_total_bets</dt><dd>১২,৩৪,৫৬৭</dd></div>\n      <div><dt>hist_status_pending</dt><dd>২</dd></div>\n      <div><dt>st_total_staked</dt><dd>১২,৩৪৫.৬৭৯</dd></div>\n      <div><dt>st_total_won</dt><dd>৯৯৯</dd></div>\n      <div><dt>st_net</dt><dd>-১,২৩৪.৫</dd></div>\n    </dl>\n    <a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/stats\">st_filter →</a>\n  \n</div>\n");
        assert_eq!(r("stats", json!({"lang":"en","stats":{"won":1,"lost":2,"total":1234567,"pending":0,"total_staked":100,"total_won_amount":0,"net_profit":50.25}})),
            "\n\n<div class=\"pm-frag\" data-pm-title=\"📊 st_title\">\n  \n    \n    <div class=\"pm-hero\">\n      <div class=\"pm-hero-ico\" aria-hidden=\"true\">📊</div>\n      <div class=\"pm-hero-lbl\">st_win_rate</div>\n      <div class=\"pm-hero-num\">33%</div>\n      <div class=\"pm-hero-sub\">st_win_loss: 1 / 2</div>\n    </div>\n    <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"33\"><i data-pm-w=\"33\"></i></div>\n    <dl class=\"pm-kv\">\n      <div><dt>st_total_bets</dt><dd>1,234,567</dd></div>\n      <div><dt>hist_status_pending</dt><dd>0</dd></div>\n      <div><dt>st_total_staked</dt><dd>100</dd></div>\n      <div><dt>st_total_won</dt><dd>0</dd></div>\n      <div><dt>st_net</dt><dd>+50.25</dd></div>\n    </dl>\n    <a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/stats\">st_filter →</a>\n  \n</div>\n");
        assert_eq!(r("stats", json!({})),
            "\n\n<div class=\"pm-frag\" data-pm-title=\"📊 st_title\">\n  \n    <p class=\"pm-error\">common_history_load_failed</p>\n  \n</div>\n");
        assert_eq!(r("history", json!({"bets":[{"status":"won","team_a":"A<","team_b":"B","runner":"R","odd":1.85,"stake":100,"created_at":"2026-01-02T03:04:05.000Z"},{"status":"pending","title":"Solo","runner":null,"odd":2,"stake":"50","created_at":"bad"}]})),
            "\n\n\n<div class=\"pm-frag\" data-pm-title=\"🎲 hist_betting_record\">\n  \n    <ul class=\"pm-list\">\n      \n      \n      \n      <li class=\"pm-item pm-rowlink\" role=\"button\" tabindex=\"0\" data-pm-row=\"{&#34;title&#34;:&#34;A&lt; vs B&#34;,&#34;tone&#34;:&#34;won&#34;,&#34;rows&#34;:[[&#34;status_label&#34;,&#34;hist_won&#34;],[&#34;mybets_selection&#34;,&#34;R&#34;],[&#34;hist_odd&#34;,&#34;1.85&#34;],[&#34;stake_label&#34;,&#34;100&#34;],[&#34;date&#34;,&#34;২/১/২০২৬, ৩:০৪:০৫ AM&#34;]]}\">\n        <span class=\"pm-item-main\">A&lt; vs B<small>R · hist_odd 1.85</small></span>\n        <span class=\"pm-chip pm-chip-green\">hist_won</span>\n      </li>\n      \n      \n      \n      <li class=\"pm-item pm-rowlink\" role=\"button\" tabindex=\"0\" data-pm-row=\"{&#34;title&#34;:&#34;Solo&#34;,&#34;tone&#34;:&#34;&#34;,&#34;rows&#34;:[[&#34;status_label&#34;,&#34;hist_status_pending&#34;],[&#34;mybets_selection&#34;,&#34;-&#34;],[&#34;hist_odd&#34;,&#34;2&#34;],[&#34;stake_label&#34;,&#34;50&#34;],[&#34;date&#34;,&#34;Invalid Date&#34;]]}\">\n        <span class=\"pm-item-main\">Solo<small> · hist_odd 2</small></span>\n        <span class=\"pm-chip\">hist_status_pending</span>\n      </li>\n      \n    </ul>\n    <a class=\"pm-btn pm-btn-gold pm-wide\" href=\"/profile/history\">view_all →</a>\n  \n</div>\n");
        assert_eq!(r("history", json!({"bets":[]})),
            "\n\n\n<div class=\"pm-frag\" data-pm-title=\"🎲 hist_betting_record\">\n  \n    <p class=\"pm-empty\">hist_no_bets</p>\n  \n</div>\n");
        assert_eq!(r("history", json!({"loadError":true,"bets":[{"status":"won"}]})),
            "\n\n\n<div class=\"pm-frag\" data-pm-title=\"🎲 hist_betting_record\">\n  \n    <p class=\"pm-error\">common_history_load_failed</p>\n  \n</div>\n");
        assert_eq!(r("streak", json!({"streak":{"current":3,"best":9,"nextMilestone":5,"nextMultiplier":1.5,"milestones":[{"streak":3,"multiplier":1.2},{"streak":5,"multiplier":1.5}],"history":[{"description":"<d>","created_at":"2026-01-02T03:04:05.000Z","amount":25}]}})),
            "\n\n<div class=\"pm-frag\" data-pm-title=\"🔥 stk_title\">\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🔥</div>\n    <div class=\"pm-hero-lbl\">stk_current</div>\n    <div class=\"pm-hero-num\">3</div>\n    <div class=\"pm-hero-sub\">stk_best</div>\n  </div>\n  \n  <div class=\"pm-note-card\">\n    <strong>stk_next_needed</strong>\n    <div>stk_next_detail</div>\n  </div>\n  \n  <h3 class=\"pm-h\">🎯 stk_milestones</h3>\n  <ul class=\"pm-list\">\n    \n    <li class=\"pm-item pm-on\">\n      <span class=\"pm-item-main\">✅ stk_wins_in_row</span>\n      <span class=\"pm-chip pm-chip-gold\">1.2x 🪙</span>\n    </li>\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-main\">🔒 stk_wins_in_row</span>\n      <span class=\"pm-chip\">claim</span>\n    </li>\n    \n  </ul>\n  <h3 class=\"pm-h\">🧾 stk_history</h3>\n  \n  <ul class=\"pm-list\">\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-main\">&lt;d&gt;<small>২/১/২০২৬</small></span>\n      <span class=\"pm-chip pm-chip-green\">+25</span>\n    </li>\n    \n  </ul>\n  \n  <p class=\"pm-foot\">stk_info_1<br>stk_info_2</p>\n</div>\n\n");
        assert_eq!(r("streak", json!({"streak":{"current":0,"best":0,"nextMilestone":null,"nextMultiplier":1,"milestones":[],"history":[]}})),
            "\n\n<div class=\"pm-frag\" data-pm-title=\"🔥 stk_title\">\n  <div class=\"pm-hero\">\n    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🔥</div>\n    <div class=\"pm-hero-lbl\">stk_current</div>\n    <div class=\"pm-hero-num\">0</div>\n    <div class=\"pm-hero-sub\">stk_best</div>\n  </div>\n  \n  <h3 class=\"pm-h\">🎯 stk_milestones</h3>\n  <ul class=\"pm-list\">\n    \n  </ul>\n  <h3 class=\"pm-h\">🧾 stk_history</h3>\n  <p class=\"pm-empty\">stk_no_history</p>\n  <p class=\"pm-foot\">stk_info_1<br>stk_info_2</p>\n</div>\n\n");
        assert_eq!(r("streak", json!({"streak":null})),
            "\n\n<div class=\"pm-frag\" data-pm-title=\"🔥 stk_title\"><p class=\"pm-error\">stk_load_error</p></div>\n\n");
        assert_eq!(r("pagination", json!({"pgPage":5,"pgTotal":10,"pgBase":"/admin/x","pgQuery":{"q":"a b","empty":"","n":null,"page":99}})),
            "<nav class=\"ui-pager\" aria-label=\"aui_pagination\">\n  <a class=\"ui-pager__btn\" href=\"/admin/x?q=a%20b&amp;page=4\" aria-label=\"aui_prev_page\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a>\n  <a class=\"ui-pager__btn\" href=\"/admin/x?q=a%20b&amp;page=1\">1</a><span class=\"ui-pager__gap\" aria-hidden=\"true\">…</span><a class=\"ui-pager__btn\" href=\"/admin/x?q=a%20b&amp;page=4\">4</a><a class=\"ui-pager__btn is-current\" href=\"/admin/x?q=a%20b&amp;page=5\" aria-current=\"page\">5</a><a class=\"ui-pager__btn\" href=\"/admin/x?q=a%20b&amp;page=6\">6</a><span class=\"ui-pager__gap\" aria-hidden=\"true\">…</span><a class=\"ui-pager__btn\" href=\"/admin/x?q=a%20b&amp;page=10\">10</a>\n  <a class=\"ui-pager__btn\" href=\"/admin/x?q=a%20b&amp;page=6\" aria-label=\"aui_next_page\"><i class=\"fas fa-chevron-right\" aria-hidden=\"true\"></i></a>\n</nav>\n");
        assert_eq!(r("pagination", json!({"pgPage":1,"pgTotal":1,"pgBase":"/x"})),
            "");
        assert_eq!(r("pagination", json!({"pgPage":1,"pgTotal":3,"currentPath":"/cur"})),
            "<nav class=\"ui-pager\" aria-label=\"aui_pagination\">\n  <a class=\"ui-pager__btn is-disabled\" href=\"/cur?page=1\" aria-label=\"aui_prev_page\" aria-disabled=\"true\" tabindex=\"-1\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a>\n  <a class=\"ui-pager__btn is-current\" href=\"/cur?page=1\" aria-current=\"page\">1</a><a class=\"ui-pager__btn\" href=\"/cur?page=2\">2</a><a class=\"ui-pager__btn\" href=\"/cur?page=3\">3</a>\n  <a class=\"ui-pager__btn\" href=\"/cur?page=2\" aria-label=\"aui_next_page\"><i class=\"fas fa-chevron-right\" aria-hidden=\"true\"></i></a>\n</nav>\n");
        assert_eq!(r("pagination", json!({"pgPage":"3","pgTotal":3,"pgBase":"/x","pgParam":"p","pgQuery":{"a":0,"b":false}})),
            "<nav class=\"ui-pager\" aria-label=\"aui_pagination\">\n  <a class=\"ui-pager__btn\" href=\"/x?a=0&amp;b=false&amp;p=2\" aria-label=\"aui_prev_page\"><i class=\"fas fa-chevron-left\" aria-hidden=\"true\"></i></a>\n  <a class=\"ui-pager__btn\" href=\"/x?a=0&amp;b=false&amp;p=1\">1</a><a class=\"ui-pager__btn\" href=\"/x?a=0&amp;b=false&amp;p=2\">2</a><a class=\"ui-pager__btn is-current\" href=\"/x?a=0&amp;b=false&amp;p=3\" aria-current=\"page\">3</a>\n  <a class=\"ui-pager__btn is-disabled\" href=\"/x?a=0&amp;b=false&amp;p=3\" aria-label=\"aui_next_page\" aria-disabled=\"true\" tabindex=\"-1\"><i class=\"fas fa-chevron-right\" aria-hidden=\"true\"></i></a>\n</nav>\n");
        for p in ["profile/modals/security-card-add", "profile/modals/security-pin-reset",
                  "profile/modals/security-pin-change", "admin/partials/ui/modal", "profile/modals/stats",
                  "profile/modals/history", "profile/modals/streak", "admin/partials/ui/pagination"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
    #[test]
    fn parity_batch3() {
        assert_eq!(r("responsible", json!({"rg": null})), concat!(
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"🛡️ rg_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  \n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🛡️</div>\n",
                "    <div class=\"pm-hero-lbl\">rg_hero_title</div>\n",
                "    <div class=\"pm-hero-sub\">rg_hero_sub</div>\n",
                "  </div>\n",
                "\n",
                "  <h3 class=\"pm-h\">💰 rg_deposit_limit</h3>\n",
                "  <p class=\"pm-sub\">rg_deposit_limit_desc</p>\n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/responsible/deposit-limit\" method=\"POST\" data-pm-form data-pm-reload=\"responsible\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "    <input class=\"pm-input\" type=\"number\" name=\"limit\" inputmode=\"numeric\" placeholder=\"rg_limit_placeholder\" min=\"0\">\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">rg_set_limit</button>\n",
                "  </form>\n",
                "\n",
                "  <h3 class=\"pm-h\">⏸️ rg_self_exclusion</h3>\n",
                "  <p class=\"pm-sub\">rg_self_exclusion_desc</p>\n",
                "  \n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/responsible/self-exclude\" method=\"POST\" data-confirm=\"rg_confirm\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "    <select class=\"pm-input\" name=\"days\" aria-label=\"rg_self_exclusion\">\n",
                "      <option value=\"1\">rg_days_1</option>\n",
                "      <option value=\"7\">rg_days_7</option>\n",
                "      <option value=\"30\">rg_days_30</option>\n",
                "      <option value=\"90\">rg_days_90</option>\n",
                "    </select>\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-danger pm-wide\">rg_take_break</button>\n",
                "  </form>\n",
                "  \n",
                "  <p class=\"pm-sub pm-center\">rg_footer_warning<br>rg_footer_help</p>\n",
                "</div>\n"));
        assert_eq!(r("responsible", json!({"rg": {"daily_deposit_limit": "1234567.891", "self_exclude_until": "2020-01-02T03:04:05.000Z"}, "csrfToken": "tok\"<"})), concat!(
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"🛡️ rg_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  \n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🛡️</div>\n",
                "    <div class=\"pm-hero-lbl\">rg_hero_title</div>\n",
                "    <div class=\"pm-hero-sub\">rg_hero_sub</div>\n",
                "  </div>\n",
                "\n",
                "  <h3 class=\"pm-h\">💰 rg_deposit_limit</h3>\n",
                "  <p class=\"pm-sub\">rg_deposit_limit_desc</p>\n",
                "  \n",
                "  <p class=\"pm-note-card\">rg_current_limit</p>\n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/responsible/deposit-limit\" method=\"POST\" data-pm-form data-pm-reload=\"responsible\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"tok&#34;&lt;\">\n",
                "    <input class=\"pm-input\" type=\"number\" name=\"limit\" inputmode=\"numeric\" placeholder=\"rg_limit_placeholder\" min=\"0\">\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">rg_set_limit</button>\n",
                "  </form>\n",
                "\n",
                "  <h3 class=\"pm-h\">⏸️ rg_self_exclusion</h3>\n",
                "  <p class=\"pm-sub\">rg_self_exclusion_desc</p>\n",
                "  \n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/responsible/self-exclude\" method=\"POST\" data-confirm=\"rg_confirm\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"tok&#34;&lt;\">\n",
                "    <select class=\"pm-input\" name=\"days\" aria-label=\"rg_self_exclusion\">\n",
                "      <option value=\"1\">rg_days_1</option>\n",
                "      <option value=\"7\">rg_days_7</option>\n",
                "      <option value=\"30\">rg_days_30</option>\n",
                "      <option value=\"90\">rg_days_90</option>\n",
                "    </select>\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-danger pm-wide\">rg_take_break</button>\n",
                "  </form>\n",
                "  \n",
                "  <p class=\"pm-sub pm-center\">rg_footer_warning<br>rg_footer_help</p>\n",
                "</div>\n"));
        assert_eq!(r("responsible", json!({"lang": "en", "loadError": true, "rg": {"daily_deposit_limit": 0, "self_exclude_until": "2999-01-02T03:04:05.000Z"}, "csrfToken": "x"})), concat!(
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"🛡️ rg_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  <p class=\"pm-error\" role=\"alert\">common_stats_load_failed</p>\n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🛡️</div>\n",
                "    <div class=\"pm-hero-lbl\">rg_hero_title</div>\n",
                "    <div class=\"pm-hero-sub\">rg_hero_sub</div>\n",
                "  </div>\n",
                "\n",
                "  <h3 class=\"pm-h\">💰 rg_deposit_limit</h3>\n",
                "  <p class=\"pm-sub\">rg_deposit_limit_desc</p>\n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/responsible/deposit-limit\" method=\"POST\" data-pm-form data-pm-reload=\"responsible\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"x\">\n",
                "    <input class=\"pm-input\" type=\"number\" name=\"limit\" inputmode=\"numeric\" placeholder=\"rg_limit_placeholder\" min=\"0\">\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">rg_set_limit</button>\n",
                "  </form>\n",
                "\n",
                "  <h3 class=\"pm-h\">⏸️ rg_self_exclusion</h3>\n",
                "  <p class=\"pm-sub\">rg_self_exclusion_desc</p>\n",
                "  \n",
                "  <p class=\"pm-msg pm-msg-err\">rg_excluded_until</p>\n",
                "  \n",
                "  <p class=\"pm-sub pm-center\">rg_footer_warning<br>rg_footer_help</p>\n",
                "</div>\n"));
        assert_eq!(r("responsible", json!({"rg": {"self_exclude_until": "2999-12-31T00:00:00.000Z"}})), concat!(
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"🛡️ rg_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  \n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">🛡️</div>\n",
                "    <div class=\"pm-hero-lbl\">rg_hero_title</div>\n",
                "    <div class=\"pm-hero-sub\">rg_hero_sub</div>\n",
                "  </div>\n",
                "\n",
                "  <h3 class=\"pm-h\">💰 rg_deposit_limit</h3>\n",
                "  <p class=\"pm-sub\">rg_deposit_limit_desc</p>\n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/responsible/deposit-limit\" method=\"POST\" data-pm-form data-pm-reload=\"responsible\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "    <input class=\"pm-input\" type=\"number\" name=\"limit\" inputmode=\"numeric\" placeholder=\"rg_limit_placeholder\" min=\"0\">\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">rg_set_limit</button>\n",
                "  </form>\n",
                "\n",
                "  <h3 class=\"pm-h\">⏸️ rg_self_exclusion</h3>\n",
                "  <p class=\"pm-sub\">rg_self_exclusion_desc</p>\n",
                "  \n",
                "  <p class=\"pm-msg pm-msg-err\">rg_excluded_until</p>\n",
                "  \n",
                "  <p class=\"pm-sub pm-center\">rg_footer_warning<br>rg_footer_help</p>\n",
                "</div>\n"));
        assert_eq!(r("agent-statement", json!({"ledger": [], "agentName": "Agent<1>"})), concat!(
                "<div class=\"ui-table-scroll\">\n",
                "  <table class=\"ui-table ag-statement\">\n",
                "    <thead>\n",
                "      <tr>\n",
                "        <th>agent_col_date</th>\n",
                "        <th class=\"u-num\">agent_kind_admin_credit</th>\n",
                "        <th class=\"u-num\">agent_kind_user_credit</th>\n",
                "        <th class=\"u-num\">agent_kind_admin_debit</th>\n",
                "        <th class=\"u-num\">agent_kind_user_debit</th>\n",
                "        <th class=\"u-num\">agent_col_balance</th>\n",
                "        <th>agent_col_note</th>\n",
                "        <th>agent_col_from_to</th>\n",
                "      </tr>\n",
                "    </thead>\n",
                "    <tbody>\n",
                "      \n",
                "        <tr><td colspan=\"8\"><div class=\"ui-empty\">agent_ledger_empty</div></td></tr>\n",
                "      \n",
                "    </tbody>\n",
                "  </table>\n",
                "</div>\n"));
        assert_eq!(r("agent-statement", json!({"agentName": "Ag", "ledger": [{"kind": "admin_credit", "amount": "1234567.891", "balance_after": 2000000, "note": "n<1>", "user_username": "u1", "created_at": "2026-01-02T15:04:05.000Z"}, {"kind": "user_credit", "amount": 500, "balance_after": "1500.5", "note": "", "user_username": "u2", "created_at": "2026-01-03T00:00:00.000Z"}, {"kind": "admin_debit", "amount": 0, "balance_after": -0.001, "created_at": "bad"}, {"kind": "user_debit", "amount": null, "balance_after": null, "note": null, "user_username": null, "created_at": null}, {"kind": "other", "amount": "x", "balance_after": "", "note": "z", "user_username": "u5", "created_at": "2026-06-06T12:30:59.000Z"}]})), concat!(
                "<div class=\"ui-table-scroll\">\n",
                "  <table class=\"ui-table ag-statement\">\n",
                "    <thead>\n",
                "      <tr>\n",
                "        <th>agent_col_date</th>\n",
                "        <th class=\"u-num\">agent_kind_admin_credit</th>\n",
                "        <th class=\"u-num\">agent_kind_user_credit</th>\n",
                "        <th class=\"u-num\">agent_kind_admin_debit</th>\n",
                "        <th class=\"u-num\">agent_kind_user_debit</th>\n",
                "        <th class=\"u-num\">agent_col_balance</th>\n",
                "        <th>agent_col_note</th>\n",
                "        <th>agent_col_from_to</th>\n",
                "      </tr>\n",
                "    </thead>\n",
                "    <tbody>\n",
                "      \n",
                "        <tr>\n",
                "          <td class=\"u-small\">২/১/২০২৬, ৩:০৪:০৫ PM</td>\n",
                "          \n",
                "            <td class=\"u-num u-success\">12,34,567.89</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "          <td class=\"u-num u-strong\">20,00,000.00</td>\n",
                "          <td class=\"u-small\">n&lt;1&gt;</td>\n",
                "          <td class=\"u-small\">agent_upline_admin → Ag</td>\n",
                "        </tr>\n",
                "      \n",
                "        <tr>\n",
                "          <td class=\"u-small\">৩/১/২০২৬, ১২:০০:০০ AM</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num u-danger\">500.00</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "          <td class=\"u-num u-strong\">1,500.50</td>\n",
                "          <td class=\"u-small\"></td>\n",
                "          <td class=\"u-small\">Ag → u2</td>\n",
                "        </tr>\n",
                "      \n",
                "        <tr>\n",
                "          <td class=\"u-small\">Invalid Date</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num u-danger\">0.00</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "          <td class=\"u-num u-strong\">-0.00</td>\n",
                "          <td class=\"u-small\"></td>\n",
                "          <td class=\"u-small\">Ag → agent_upline_admin</td>\n",
                "        </tr>\n",
                "      \n",
                "        <tr>\n",
                "          <td class=\"u-small\">১/১/১৯৭০, ১২:০০:০০ AM</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num u-success\">0.00</td>\n",
                "          \n",
                "          <td class=\"u-num u-strong\">0.00</td>\n",
                "          <td class=\"u-small\"></td>\n",
                "          <td class=\"u-small\">— → Ag</td>\n",
                "        </tr>\n",
                "      \n",
                "        <tr>\n",
                "          <td class=\"u-small\">৬/৬/২০২৬, ১২:৩০:৫৯ PM</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "          <td class=\"u-num u-strong\">0.00</td>\n",
                "          <td class=\"u-small\">z</td>\n",
                "          <td class=\"u-small\">u5 → Ag</td>\n",
                "        </tr>\n",
                "      \n",
                "    </tbody>\n",
                "  </table>\n",
                "</div>\n"));
        assert_eq!(r("agent-statement", json!({"lang": "en", "agentName": "Ag", "ledger": [{"kind": "user_credit", "amount": 1234.5, "balance_after": 99.999, "note": "hi", "user_username": "u", "created_at": "2026-01-02T15:04:05.000Z"}]})), concat!(
                "<div class=\"ui-table-scroll\">\n",
                "  <table class=\"ui-table ag-statement\">\n",
                "    <thead>\n",
                "      <tr>\n",
                "        <th>agent_col_date</th>\n",
                "        <th class=\"u-num\">agent_kind_admin_credit</th>\n",
                "        <th class=\"u-num\">agent_kind_user_credit</th>\n",
                "        <th class=\"u-num\">agent_kind_admin_debit</th>\n",
                "        <th class=\"u-num\">agent_kind_user_debit</th>\n",
                "        <th class=\"u-num\">agent_col_balance</th>\n",
                "        <th>agent_col_note</th>\n",
                "        <th>agent_col_from_to</th>\n",
                "      </tr>\n",
                "    </thead>\n",
                "    <tbody>\n",
                "      \n",
                "        <tr>\n",
                "          <td class=\"u-small\">02/01/2026, 15:04:05</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num u-danger\">1,234.50</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "            <td class=\"u-num ag-statement__dash\">-</td>\n",
                "          \n",
                "          <td class=\"u-num u-strong\">100.00</td>\n",
                "          <td class=\"u-small\">hi</td>\n",
                "          <td class=\"u-small\">Ag → u</td>\n",
                "        </tr>\n",
                "      \n",
                "    </tbody>\n",
                "  </table>\n",
                "</div>\n"));
        assert_eq!(r("filter-bar", json!({})), concat!(
                "<form class=\"ui-filterbar\" method=\"GET\" action=\"\" role=\"search\">\n",
                "  \n",
                "      \n",
                "    </form>\n"));
        assert_eq!(r("filter-bar", json!({"fbAction": "/admin/x?a=1&b=2", "fbHidden": {"a": 1, "b": null, "c": "", "d": 0, "e": false, "f": "x<y"}, "fbSearch": {"name": "q", "value": "v\"<", "placeholder": "Search…"}, "fbDates": {"fromValue": "2026-01-01", "toName": "to2", "toValue": ""}, "fbExtraHtml": "<select name=\"s\"></select>", "fbChips": [{"label": "All", "href": "/x", "active": true, "count": 0}, {"label": "<P>", "href": "/x?s=p", "active": false, "count": null}, {"label": "Done", "href": "/x?s=d", "count": 12}]})), concat!(
                "<form class=\"ui-filterbar\" method=\"GET\" action=\"/admin/x?a=1&amp;b=2\" role=\"search\">\n",
                "  <input type=\"hidden\" name=\"a\" value=\"1\"><input type=\"hidden\" name=\"d\" value=\"0\"><input type=\"hidden\" name=\"e\" value=\"false\"><input type=\"hidden\" name=\"f\" value=\"x&lt;y\">\n",
                "    <div class=\"ui-filterbar__search\">\n",
                "    <label class=\"sr-only\" for=\"fb-q\">Search…</label>\n",
                "    <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n",
                "    <input class=\"ui-input\" type=\"search\" id=\"fb-q\" name=\"q\" value=\"v&#34;&lt;\" placeholder=\"Search…\">\n",
                "  </div>\n",
                "      <div class=\"ui-filterbar__dates\">\n",
                "    <label class=\"sr-only\" for=\"fb-from\">aui_date_from</label>\n",
                "    <input class=\"ui-input\" type=\"date\" id=\"fb-from\" name=\"from\" value=\"2026-01-01\" aria-label=\"aui_date_from\">\n",
                "    <span class=\"u-text-2\" aria-hidden=\"true\">–</span>\n",
                "    <label class=\"sr-only\" for=\"fb-to\">aui_date_to</label>\n",
                "    <input class=\"ui-input\" type=\"date\" id=\"fb-to\" name=\"to2\" value=\"\" aria-label=\"aui_date_to\">\n",
                "  </div>\n",
                "    <select name=\"s\"></select>\n",
                "    <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-filter\" aria-hidden=\"true\"></i><span>aui_apply_filter</span></button>\n",
                "      <div class=\"ui-filterbar__chips\" role=\"group\" aria-label=\"aui_status_filter\">\n",
                "        <a class=\"ui-chip is-active\" href=\"/x\" aria-current=\"true\"><span>All</span><span class=\"ui-chip__count\">0</span></a>\n",
                "        <a class=\"ui-chip\" href=\"/x?s=p\"><span>&lt;P&gt;</span></a>\n",
                "        <a class=\"ui-chip\" href=\"/x?s=d\"><span>Done</span><span class=\"ui-chip__count\">12</span></a>\n",
                "      </div>\n",
                "  </form>\n"));
        assert_eq!(r("filter-bar", json!({"currentPath": "/cur", "fbChips": [{"label": "A", "href": "/a"}]})), concat!(
                "<form class=\"ui-filterbar\" method=\"GET\" action=\"/cur\" role=\"search\">\n",
                "  \n",
                "      \n",
                "      <div class=\"ui-filterbar__chips\" role=\"group\" aria-label=\"aui_status_filter\">\n",
                "        <a class=\"ui-chip\" href=\"/a\"><span>A</span></a>\n",
                "      </div>\n",
                "  </form>\n"));
        assert_eq!(r("filter-bar", json!({"fbSearch": {"name": "s"}})), concat!(
                "<form class=\"ui-filterbar\" method=\"GET\" action=\"\" role=\"search\">\n",
                "  \n",
                "    <div class=\"ui-filterbar__search\">\n",
                "    <label class=\"sr-only\" for=\"fb-s\">aui_search</label>\n",
                "    <i class=\"fas fa-magnifying-glass\" aria-hidden=\"true\"></i>\n",
                "    <input class=\"ui-input\" type=\"search\" id=\"fb-s\" name=\"s\" value=\"\" placeholder=\"aui_search\">\n",
                "  </div>\n",
                "      \n",
                "    <button type=\"submit\" class=\"ui-btn ui-btn--secondary\"><i class=\"fas fa-filter\" aria-hidden=\"true\"></i><span>aui_apply_filter</span></button>\n",
                "    </form>\n"));
        assert_eq!(r("vip", json!({"vip": null})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"👑 vip_program\"><p class=\"pm-error\">common_stats_load_failed</p></div>\n",
                "\n"));
        assert_eq!(r("vip", json!({"cards": [{"id": 7, "claimed": false, "level_name": "", "to_level": 3}, {"id": 8, "claimed": true, "level_name": "Gold", "to_level": 4, "amount": 100000}], "vip": {"current": {"name": "Silver<1>"}, "level": 2, "totalTurnover": "1234567.891", "progress": 555, "toNext": 4444.5, "next": {"name": "Gold"}, "levels": [{"level": 1, "name": "Bronze", "min_turnover": 0, "upgrade_bonus": 0}, {"level": 2, "name": "Silver", "min_turnover": "100000", "upgrade_bonus": 50}, {"level": 3, "name": "Gold", "min_turnover": 9999999, "upgrade_bonus": "100"}]}})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"👑 vip_program\">\n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">👑</div>\n",
                "    <div class=\"pm-hero-lbl\">Silver&lt;1&gt;</div>\n",
                "    <div class=\"pm-hero-sub\">vip_level 2</div>\n",
                "  </div>\n",
                "\n",
                "\n",
                "\n",
                "<section class=\"vsc-wrap\" aria-label=\"vip_gift_cards\"\n",
                "  data-vsc-hint=\"vip_card_scratch_hint\" data-vsc-error=\"vip_card_error\" data-vsc-won=\"vip_card_won\">\n",
                "  <h3 class=\"vsc-title\">🎁 vip_gift_cards</h3>\n",
                "  <div class=\"vsc-list\">\n",
                "    \n",
                "    <div class=\"vsc-card\" data-vsc-id=\"7\">\n",
                "      <div class=\"vsc-prize\">\n",
                "        <span class=\"vsc-amt\"></span>\n",
                "        <small class=\"vsc-lbl\">VIP 3 — upgrade_bonus</small>\n",
                "      </div>\n",
                "      \n",
                "      <canvas class=\"vsc-cover\" aria-hidden=\"true\"></canvas>\n",
                "      <button type=\"button\" class=\"vsc-open\">vip_card_scratch_hint</button>\n",
                "      \n",
                "    </div>\n",
                "    \n",
                "    <div class=\"vsc-card vsc-done\" data-vsc-id=\"8\">\n",
                "      <div class=\"vsc-prize\">\n",
                "        <span class=\"vsc-amt\">৳১,০০,০০০</span>\n",
                "        <small class=\"vsc-lbl\">VIP Gold — vip_card_won</small>\n",
                "      </div>\n",
                "      \n",
                "    </div>\n",
                "    \n",
                "  </div>\n",
                "</section>\n",
                "\n",
                "  <div class=\"pm-row\"><span>total_turnover</span><strong>১২,৩৪,৫৬৭.৮৯১</strong></div>\n",
                "  <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"1000\" aria-valuenow=\"555\"><i data-pm-w=\"55.5\"></i></div>\n",
                "  <div class=\"pm-sub\">progress_label 555 / vip_progress_max</div>\n",
                "  \n",
                "  <p class=\"pm-note-card\">next_level <strong>Gold</strong> need_more <strong>৪,৪৪৪.৫</strong> turnover_required</p>\n",
                "  \n",
                "  <a class=\"pm-btn pm-wide\" href=\"/profile/loyalty\" data-pm=\"loyalty\">⭐ loy_title</a>\n",
                "  <h3 class=\"pm-h\">vip_levels</h3>\n",
                "  <ul class=\"pm-list\">\n",
                "    \n",
                "    <li class=\"pm-item pm-on\">\n",
                "      <span class=\"pm-item-main\">✅ Bronze (level_paren 1)<small>turnover_label ০</small></span>\n",
                "      \n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item pm-cur\">\n",
                "      <span class=\"pm-item-main\">✅ Silver (level_paren 2)<small>turnover_label ১,০০,০০০</small></span>\n",
                "      <span class=\"pm-chip pm-chip-gold\">+50 upgrade_bonus</span>\n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">🔒 Gold (level_paren 3)<small>turnover_label ৯৯,৯৯,৯৯৯</small></span>\n",
                "      <span class=\"pm-chip pm-chip-gold\">+100 upgrade_bonus</span>\n",
                "    </li>\n",
                "    \n",
                "  </ul>\n",
                "</div>\n",
                "\n"));
        assert_eq!(r("vip", json!({"lang": "en", "vip": {"current": {"name": "Diamond"}, "level": 5, "totalTurnover": 1234567, "progress": 1000, "toNext": 0, "next": null, "levels": [{"level": 5, "name": "Diamond", "min_turnover": 1000000, "upgrade_bonus": 500}]}})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"👑 vip_program\">\n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">👑</div>\n",
                "    <div class=\"pm-hero-lbl\">Diamond</div>\n",
                "    <div class=\"pm-hero-sub\">vip_level 5</div>\n",
                "  </div>\n",
                "\n",
                "\n",
                "\n",
                "  <div class=\"pm-row\"><span>total_turnover</span><strong>1,234,567</strong></div>\n",
                "  <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"1000\" aria-valuenow=\"1000\"><i data-pm-w=\"100\"></i></div>\n",
                "  <div class=\"pm-sub\">progress_label 1000 / vip_progress_max</div>\n",
                "  <p class=\"pm-note-card\">max_vip_reached</p>\n",
                "  <a class=\"pm-btn pm-wide\" href=\"/profile/loyalty\" data-pm=\"loyalty\">⭐ loy_title</a>\n",
                "  <h3 class=\"pm-h\">vip_levels</h3>\n",
                "  <ul class=\"pm-list\">\n",
                "    \n",
                "    <li class=\"pm-item pm-cur\">\n",
                "      <span class=\"pm-item-main\">✅ Diamond (level_paren 5)<small>turnover_label 1,000,000</small></span>\n",
                "      <span class=\"pm-chip pm-chip-gold\">+500 upgrade_bonus</span>\n",
                "    </li>\n",
                "    \n",
                "  </ul>\n",
                "</div>\n",
                "\n"));
        let hub = r("home-hub-css", json!({}));
        assert_eq!(hub.chars().count(), 3211);
        assert!(hub.starts_with("  .home-hub { margin: 4px 12px 14px; padding: 12px; border-radius: 14px; background: var(--bg-surface); border: 1px soli"), "{hub}");
        assert!(hub.contains(".home-hub .hh-tab.active, .home-hub .hh-tab.active:hover { background: var(--grad-gold) !important;"), "{hub}");
        assert!(hub.ends_with("-column: 1 / -1; text-align: center; padding: 14px; font-size: 12px; color: var(--text-muted); text-decoration: none; }\n"), "{hub}");
        assert_eq!(r("form-field", json!({"ffName": "note", "ffLabel": "Note<1>", "ffType": "text", "ffValue": "v\"<", "ffPlaceholder": "ph", "ffHelp": "help", "ffError": "err!", "ffRequired": true, "ffAttrs": {"maxlength": 50, "data-x": "a&b"}})), concat!(
                "<div class=\"ui-field is-invalid\">\n",
                "  <label class=\"ui-label\" for=\"ff-note\">Note&lt;1&gt;<span class=\"ui-label__req\" aria-hidden=\"true\">*</span></label>\n",
                "    <input class=\"ui-input\" id=\"ff-note\" name=\"note\" type=\"text\" value=\"v&#34;&lt;\" placeholder=\"ph\" maxlength=\"50\" data-x=\"a&amp;b\" aria-invalid=\"true\" aria-describedby=\"ff-note-help ff-note-err\" required>\n",
                "    <p class=\"ui-help\" id=\"ff-note-help\">help</p>\n",
                "  <p class=\"ui-error-text\" id=\"ff-note-err\"><i class=\"fas fa-circle-exclamation\" aria-hidden=\"true\"></i><span>err!</span></p>\n",
                "</div>\n"));
        assert_eq!(r("form-field", json!({"ffName": "status", "ffLabel": "Status", "ffType": "select", "ffValue": 2, "ffOptions": [{"value": 1, "label": "One"}, {"value": "2", "label": "Two"}, {"value": 3, "label": "<Three>", "selected": true}, {"value": 4, "label": "Four", "selected": null}]})), concat!(
                "<div class=\"ui-field\">\n",
                "  <label class=\"ui-label\" for=\"ff-status\">Status</label>\n",
                "    <select class=\"ui-select\" id=\"ff-status\" name=\"status\">\n",
                "        <option value=\"1\">One</option>\n",
                "        <option value=\"2\" selected>Two</option>\n",
                "        <option value=\"3\" selected>&lt;Three&gt;</option>\n",
                "        <option value=\"4\">Four</option>\n",
                "      </select>\n",
                "    \n",
                "  \n",
                "</div>\n"));
        assert_eq!(r("form-field", json!({"ffName": "msg", "ffLabel": "Msg", "ffType": "textarea", "ffValue": null, "ffFull": true})), concat!(
                "<div class=\"ui-field ui-form-grid__full\">\n",
                "  <label class=\"ui-label\" for=\"ff-msg\">Msg</label>\n",
                "    <textarea class=\"ui-textarea\" id=\"ff-msg\" name=\"msg\" rows=\"4\" placeholder=\"\"></textarea>\n",
                "    \n",
                "  \n",
                "</div>\n"));
        assert_eq!(r("form-field", json!({"ffName": "api_key", "ffLabel": "Key", "ffSecret": true, "ffValue": "••••1234", "ffDisabled": true})), concat!(
                "<div class=\"ui-field\">\n",
                "  <label class=\"ui-label\" for=\"ff-api_key\">Key</label>\n",
                "    <div class=\"ui-secret\">\n",
                "    <input class=\"ui-input\" id=\"ff-api_key\" name=\"api_key\" type=\"password\" value=\"••••1234\" placeholder=\"\" autocomplete=\"off\" spellcheck=\"false\" disabled>\n",
                "    <button type=\"button\" class=\"ui-secret__toggle\" data-secret-toggle=\"ff-api_key\" aria-label=\"aui_show_secret\" data-label-show=\"aui_show_secret\" data-label-hide=\"aui_hide_secret\" aria-pressed=\"false\"><i class=\"fas fa-eye\" aria-hidden=\"true\"></i></button>\n",
                "  </div>\n",
                "    \n",
                "  \n",
                "</div>\n"));
        assert_eq!(r("form-field", json!({"ffName": "a b.c/d", "ffLabel": "L"})), concat!(
                "<div class=\"ui-field\">\n",
                "  <label class=\"ui-label\" for=\"ff-a-b-c-d\">L</label>\n",
                "    <input class=\"ui-input\" id=\"ff-a-b-c-d\" name=\"a b.c/d\" type=\"text\" value=\"\" placeholder=\"\">\n",
                "    \n",
                "  \n",
                "</div>\n"));
        assert_eq!(r("loyalty", json!({"loyalty": null})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"⭐ loy_title\"><p class=\"pm-error\">common_stats_load_failed</p></div>\n",
                "\n"));
        assert_eq!(r("loyalty", json!({"csrfToken": "tok", "loyalty": {"points": 600, "coinValue": 1234.5, "minRedeem": 100, "history": [{"reason": "earn", "points": 50, "created_at": "2026-01-02T15:04:05.000Z"}, {"reason": "redeem", "points": -100, "created_at": "2026-01-03T00:00:00.000Z"}, {"reason": "earn", "points": 0, "created_at": "bad"}]}, "vip": {"current": {"name": "Gold"}, "level": 3, "progress": 42.5, "toNext": 12345, "next": {"name": "Plat"}}})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"⭐ loy_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">⭐</div>\n",
                "    <div class=\"pm-hero-lbl\">loy_your_points</div>\n",
                "    <div class=\"pm-hero-num\">৬০০</div>\n",
                "    <div class=\"pm-hero-sub\">loy_coin_value</div>\n",
                "  </div>\n",
                "  \n",
                "  <div class=\"pm-row\"><span>👑 VIP Gold (loy_level 3)</span><a class=\"pm-chip pm-chip-gold\" href=\"/profile/vip\" data-pm=\"vip\">loy_details →</a></div>\n",
                "  <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"42.5\"><i data-pm-w=\"42.5\"></i></div>\n",
                "  <div class=\"pm-sub\">loy_to_next</div>\n",
                "  \n",
                "\n",
                "  <h3 class=\"pm-h\">🛍️ loy_redemption_shop</h3>\n",
                "  <ul class=\"pm-list\">\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_10<small>loy_points_needed</small></span>\n",
                "      \n",
                "      <form action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "        <input type=\"hidden\" name=\"_csrf\" value=\"tok\">\n",
                "        <input type=\"hidden\" name=\"points\" value=\"100\">\n",
                "        <button type=\"submit\" class=\"pm-btn pm-btn-gold\">loy_redeem</button>\n",
                "      </form>\n",
                "      \n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_50<small>loy_points_needed</small></span>\n",
                "      \n",
                "      <form action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "        <input type=\"hidden\" name=\"_csrf\" value=\"tok\">\n",
                "        <input type=\"hidden\" name=\"points\" value=\"500\">\n",
                "        <button type=\"submit\" class=\"pm-btn pm-btn-gold\">loy_redeem</button>\n",
                "      </form>\n",
                "      \n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_100<small>loy_points_needed</small></span>\n",
                "      <span class=\"pm-chip\">loy_not_enough_points</span>\n",
                "    </li>\n",
                "    \n",
                "  </ul>\n",
                "\n",
                "  <h3 class=\"pm-h\">🔄 loy_custom_convert</h3>\n",
                "  <p class=\"pm-sub\">loy_convert_rate</p>\n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"tok\">\n",
                "    <input class=\"pm-input\" type=\"number\" name=\"points\" inputmode=\"numeric\" placeholder=\"loy_convert_placeholder\" min=\"100\" max=\"600\" required>\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">🔄 loy_convert_button</button>\n",
                "  </form>\n",
                "  \n",
                "\n",
                "  <h3 class=\"pm-h\">📜 loy_history</h3>\n",
                "  \n",
                "  <ul class=\"pm-list\">\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">🎮 loy_earned<small>২/১/২০২৬</small></span>\n",
                "      <strong class=\"pm-pos\">+50</strong>\n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">🔄 loy_converted<small>৩/১/২০২৬</small></span>\n",
                "      <strong class=\"pm-neg\">-100</strong>\n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">🎮 loy_earned<small>Invalid Date</small></span>\n",
                "      <strong class=\"pm-pos\">+0</strong>\n",
                "    </li>\n",
                "    \n",
                "  </ul>\n",
                "  \n",
                "</div>\n",
                "\n"));
        assert_eq!(r("loyalty", json!({"lang": "en", "loyalty": {"points": 50, "coinValue": 5, "minRedeem": 100, "history": []}, "vip": null})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"⭐ loy_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">⭐</div>\n",
                "    <div class=\"pm-hero-lbl\">loy_your_points</div>\n",
                "    <div class=\"pm-hero-num\">50</div>\n",
                "    <div class=\"pm-hero-sub\">loy_coin_value</div>\n",
                "  </div>\n",
                "  \n",
                "\n",
                "  <h3 class=\"pm-h\">🛍️ loy_redemption_shop</h3>\n",
                "  <ul class=\"pm-list\">\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_10<small>loy_points_needed</small></span>\n",
                "      <span class=\"pm-chip\">loy_not_enough_points</span>\n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_50<small>loy_points_needed</small></span>\n",
                "      <span class=\"pm-chip\">loy_not_enough_points</span>\n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_100<small>loy_points_needed</small></span>\n",
                "      <span class=\"pm-chip\">loy_not_enough_points</span>\n",
                "    </li>\n",
                "    \n",
                "  </ul>\n",
                "\n",
                "  <h3 class=\"pm-h\">🔄 loy_custom_convert</h3>\n",
                "  <p class=\"pm-sub\">loy_convert_rate</p>\n",
                "  <p class=\"pm-note-card\">loy_min_required</p>\n",
                "\n",
                "  <h3 class=\"pm-h\">📜 loy_history</h3>\n",
                "  <p class=\"pm-empty\">loy_no_history</p>\n",
                "</div>\n",
                "\n"));
        assert_eq!(r("loyalty", json!({"loyalty": {"points": 1000, "coinValue": 100, "minRedeem": 100, "history": null}, "vip": {"current": null, "level": 0, "progress": 0, "toNext": 0, "next": null}})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"⭐ loy_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  <div class=\"pm-hero\">\n",
                "    <div class=\"pm-hero-ico\" aria-hidden=\"true\">⭐</div>\n",
                "    <div class=\"pm-hero-lbl\">loy_your_points</div>\n",
                "    <div class=\"pm-hero-num\">১,০০০</div>\n",
                "    <div class=\"pm-hero-sub\">loy_coin_value</div>\n",
                "  </div>\n",
                "  \n",
                "  <div class=\"pm-row\"><span>👑 VIP digit_zero (loy_level 0)</span><a class=\"pm-chip pm-chip-gold\" href=\"/profile/vip\" data-pm=\"vip\">loy_details →</a></div>\n",
                "  <div class=\"pm-bar\" role=\"progressbar\" aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"0\"><i data-pm-w=\"0\"></i></div>\n",
                "  <div class=\"pm-sub\">loy_max_level</div>\n",
                "  \n",
                "\n",
                "  <h3 class=\"pm-h\">🛍️ loy_redemption_shop</h3>\n",
                "  <ul class=\"pm-list\">\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_10<small>loy_points_needed</small></span>\n",
                "      \n",
                "      <form action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "        <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "        <input type=\"hidden\" name=\"points\" value=\"100\">\n",
                "        <button type=\"submit\" class=\"pm-btn pm-btn-gold\">loy_redeem</button>\n",
                "      </form>\n",
                "      \n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_50<small>loy_points_needed</small></span>\n",
                "      \n",
                "      <form action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "        <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "        <input type=\"hidden\" name=\"points\" value=\"500\">\n",
                "        <button type=\"submit\" class=\"pm-btn pm-btn-gold\">loy_redeem</button>\n",
                "      </form>\n",
                "      \n",
                "    </li>\n",
                "    \n",
                "    <li class=\"pm-item\">\n",
                "      <span class=\"pm-item-main\">loy_item_100<small>loy_points_needed</small></span>\n",
                "      \n",
                "      <form action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "        <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "        <input type=\"hidden\" name=\"points\" value=\"1000\">\n",
                "        <button type=\"submit\" class=\"pm-btn pm-btn-gold\">loy_redeem</button>\n",
                "      </form>\n",
                "      \n",
                "    </li>\n",
                "    \n",
                "  </ul>\n",
                "\n",
                "  <h3 class=\"pm-h\">🔄 loy_custom_convert</h3>\n",
                "  <p class=\"pm-sub\">loy_convert_rate</p>\n",
                "  \n",
                "  <form class=\"pm-form\" action=\"/profile/loyalty/redeem\" method=\"POST\" data-pm-form data-pm-reload=\"loyalty\">\n",
                "    <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "    <input class=\"pm-input\" type=\"number\" name=\"points\" inputmode=\"numeric\" placeholder=\"loy_convert_placeholder\" min=\"100\" max=\"1000\" required>\n",
                "    <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">🔄 loy_convert_button</button>\n",
                "  </form>\n",
                "  \n",
                "\n",
                "  <h3 class=\"pm-h\">📜 loy_history</h3>\n",
                "  <p class=\"pm-empty\">loy_no_history</p>\n",
                "</div>\n",
                "\n"));
        assert_eq!(r("sms-health", json!({"health": {"codes": [], "phones": [], "missed": []}})), concat!(
                "\n",
                "<section class=\"ui-card smsd-card smsh\">\n",
                "  <h2>smsh_title</h2>\n",
                "  <p class=\"u-small u-text-2\">smsh_live</p>\n",
                "\n",
                "  \n",
                "  \n",
                "\n",
                "  <p class=\"u-text-2\">smsh_none</p>\n",
                "  \n",
                "</section>\n",
                "\n",
                "<section class=\"ui-card smsd-card smsh\">\n",
                "  <h2>smsh_missed</h2>\n",
                "  <p class=\"u-text-2\">smsh_missed_none</p>\n",
                "  \n",
                "  \n",
                "</section>\n"));
        let sms = r("sms-health", json!({"health": {"codes": [{"name": "Phone<1>", "state": "waiting", "expiresAt": "2026-09-02T15:04:05.000Z", "attempts": 0, "tryAt": null}, {"name": "P2", "state": "wrong", "expiresAt": null, "attempts": 3, "tryAt": "2026-01-02T03:04:05.000Z"}], "unknownCodeAt": "2026-09-02T15:04:05.000Z", "phones": [{"id": 9, "name": "Pixel<9>", "ready": false, "left": 2, "model": "Pixel 8", "android": "14", "version": "1.0.5", "seen": "2026-09-02T15:04:05.000Z", "steps": [{"key": "paired", "state": "ok", "vars": {}}, {"key": "queue", "state": "warn", "vars": {"n": 3}}, {"key": "contact", "state": "bad", "vars": {}}, {"key": "autostart", "state": "look", "vars": {}}], "numbers": [{"provider": "bkash", "number": "01<7>", "type": "personal", "ready": true, "steps": [{"key": "method", "state": "ok", "vars": {}}, {"key": "format", "state": "bad", "vars": {"n": 2}}]}, {"provider": "zzz", "number": "02", "type": "agent", "ready": false, "steps": []}]}], "missed": [{"id": 1, "method": "bkash", "amount": 1234567.891, "status": "pending", "username": "u<0>", "at": "2026-09-02T15:04:05.000Z", "reasons": []}, {"id": 2, "method": "nagad", "amount": 500, "status": "hand", "username": "u<1>", "at": "2026-09-02T15:04:05.000Z", "reasons": ["mode_off", "not_on"]}, {"id": 3, "method": "rocket", "amount": "2500.5", "status": "pending", "username": "u<2>", "at": "2026-09-02T15:04:05.000Z", "reasons": ["mode_off", "not_on"]}, {"id": 4, "method": "upay", "amount": 0, "status": "hand", "username": "u<3>", "at": "2026-09-02T15:04:05.000Z", "reasons": ["mode_off", "not_on"]}, {"id": 5, "method": "bkash", "amount": 99, "status": "pending", "username": "u<4>", "at": "2026-09-02T15:04:05.000Z", "reasons": ["mode_off", "not_on"]}, {"id": 6, "method": "nagad", "amount": 100000, "status": "hand", "username": "u<5>", "at": "2026-09-02T15:04:05.000Z", "reasons": ["mode_off", "not_on"]}, {"id": 7, "method": "zzz", "amount": 7, "status": "pending", "username": "u<6>", "at": "2026-09-02T15:04:05.000Z", "reasons": ["mode_off", "not_on"]}]}}));
        assert_eq!(sms.chars().count(), 4748);
        assert!(sms.contains("itle</h2>\n  <p class=\"u-small u-text-2\">smsh_live</p>\n\n  \n  <article class=\"smsd-item smsh-code\" data-code-state=\"waiting\">\n    <header class=\"u-row smsd-head\"><strong>Phone&lt;1&gt;</strong><span class=\"ui-badge ui-badge--sm ui-badge--info\">smsh_code_waiting</span></header>\n    <p class=\"u-small\">smsh_code_waiting_fix</p>\n  </article>\n  \n  <article class=\"smsd-item smsh-code\" data-code-state=\"wrong\">\n    <header class=\"u-row smsd-head\"><strong>P2</strong><span class=\"ui-badg"), "{sms}");
        assert!(sms.contains(" <p class=\"u-danger u-small\">smsh_code_unknown</p>\n\n  \n  \n  <article class=\"smsd-item smsh-phone\" data-phone=\"9\">\n    <header class=\"u-row smsd-head\"><strong>Pixel&lt;9&gt;</strong>\n      <span class=\"ui-badge ui-badge--sm ui-badge--danger\">smsh_left</span></header>\n    <p class=\"u-small u-text-2\">Pixel 8 · Android 14 · App 1.0.5 · smsd_last_seen: 02 Sept, 21:04</p>\n    \n    \n    \n    <ul class=\"smsh-list\">\n      <li class=\"is-bad\" data-step=\"contact\"><i aria-hidden=\"true\">✗<"), "{sms}");
        assert!(sms.contains("0.5 · smsd_last_seen: 02 Sept, 21:04</p>\n    \n    \n    \n    <ul class=\"smsh-list\">\n      <li class=\"is-bad\" data-step=\"contact\"><i aria-hidden=\"true\">✗</i><div><b>smsh_contact_no</b><span>smsh_contact_fix</span></div></li>\n    \n      <li class=\"is-warn\" data-step=\"queue\"><i aria-hidden=\"true\">!</i><div><b>smsh_queue_no</b><span>smsh_queue_fix</span></div></li>\n    \n      <li class=\"is-look\" data-step=\"autostart\"><i aria-hidden=\"true\">?</i><div><b>smsh_autostart_no</b><span>sm"), "{sms}");
        assert!(sms.contains("><span data-step=\"method\">✓ smsh_method</span></p>\n    \n    <h3 class=\"smsh-num\">undefined · 02 · account_type_agent</h3>\n    \n    \n    \n  </article>\n  \n</section>\n\n<section class=\"ui-card smsd-card smsh\">\n  <h2>smsh_missed</h2>\n  \n  \n  \n  <article class=\"smsd-item\" data-missed=\"1\">\n    <header class=\"u-row smsd-head\"><strong>#1 · bKash · ৳1,234,567.891</strong>\n      <span class=\"ui-badge ui-badge--sm ui-badge--warning\">smsh_st_pending</span></header>\n    <p class=\"u-small u"), "{sms}");
        assert!(sms.contains("sr_mode_off</li><li>smsr_not_on</li></ul>\n  </article>\n  \n  <details class=\"smsd-more smsh-more\"><summary>smsh_more</summary><div class=\"smsd-list\">\n  <article class=\"smsd-item\" data-missed=\"6\">\n    <header class=\"u-row smsd-head\"><strong>#6 · Nagad · ৳100,000</strong>\n      <span class=\"ui-badge ui-badge--sm ui-badge--neutral\">smsh_st_hand</span></header>\n    <p class=\"u-small u-text-2\">u&lt;5&gt; · 02 Sept, 21:04</p>\n    <ul class=\"smsh-why\"><li>smsr_mode_off</li><li>smsr_n"), "{sms}");
        assert!(sms.contains("n</li></ul>\n  </article>\n  \n  \n  <article class=\"smsd-item\" data-missed=\"7\">\n    <header class=\"u-row smsd-head\"><strong>#7 ·  · ৳7</strong>\n      <span class=\"ui-badge ui-badge--sm ui-badge--warning\">smsh_st_pending</span></header>\n    <p class=\"u-small u-text-2\">u&lt;6&gt; · 02 Sept, 21:04</p>\n    <ul class=\"smsh-why\"><li>smsr_mode_off</li><li>smsr_not_on</li></ul>\n  </article>\n  \n  </div></details>\n</section>\n"), "{sms}");
        assert!(sms.starts_with("\n<section class=\"ui-card smsd-card smsh\">\n  <h2>smsh_title</h2>\n  <p class=\"u-small u-text-2\">smsh_live</p>\n\n  \n  <article class=\"smsd-item smsh-code\" data-code-state=\"waiting\">\n    <header class=\"u-r"), "{sms}");
        assert!(sms.ends_with("</span></header>\n    <p class=\"u-small u-text-2\">u&lt;6&gt; · 02 Sept, 21:04</p>\n    <ul class=\"smsh-why\"><li>smsr_mode_off</li><li>smsr_not_on</li></ul>\n  </article>\n  \n  </div></details>\n</section>\n"), "{sms}");
        assert_eq!(r("sms-health", json!({"health": {"codes": [], "unknownCodeAt": null, "missed": [{"id": 1, "method": "bkash", "amount": 1234567.891, "status": "pending", "username": "u<0>", "at": "2026-09-02T15:04:05.000Z", "reasons": []}], "phones": [{"id": 1, "name": "P", "ready": true, "left": 0, "model": null, "android": null, "version": null, "seen": null, "steps": [], "numbers": []}]}})), concat!(
                "\n",
                "<section class=\"ui-card smsd-card smsh\">\n",
                "  <h2>smsh_title</h2>\n",
                "  <p class=\"u-small u-text-2\">smsh_live</p>\n",
                "\n",
                "  \n",
                "  \n",
                "\n",
                "  \n",
                "  \n",
                "  <article class=\"smsd-item smsh-phone\" data-phone=\"1\">\n",
                "    <header class=\"u-row smsd-head\"><strong>P</strong>\n",
                "      <span class=\"ui-badge ui-badge--sm ui-badge--success\">smsh_ready</span></header>\n",
                "    <p class=\"u-small u-text-2\"></p>\n",
                "    \n",
                "    \n",
                "    \n",
                "    \n",
                "    \n",
                "  </article>\n",
                "  \n",
                "</section>\n",
                "\n",
                "<section class=\"ui-card smsd-card smsh\">\n",
                "  <h2>smsh_missed</h2>\n",
                "  \n",
                "  \n",
                "  \n",
                "  <article class=\"smsd-item\" data-missed=\"1\">\n",
                "    <header class=\"u-row smsd-head\"><strong>#1 · bKash · ৳1,234,567.891</strong>\n",
                "      <span class=\"ui-badge ui-badge--sm ui-badge--warning\">smsh_st_pending</span></header>\n",
                "    <p class=\"u-small u-text-2\">u&lt;0&gt; · 02 Sept, 21:04</p>\n",
                "    <ul class=\"smsh-why\"></ul>\n",
                "  </article>\n",
                "  \n",
                "  \n",
                "</section>\n"));
        let feat = r("home-features", json!({"cspNonce": "n\"<1"}));
        assert_eq!(feat.chars().count(), 4041);
        assert!(feat.starts_with("<!-- ===== Why Choose Us + Trust (compact; footer লোগোর নিচে, লাইসেন্স ব্যাজের উপরে) ===== -->\n<style nonce=\"n&#34;&lt;1\">\n/* \"body\" প্রিফিক্স: reference-theme.css-এর `body .why-us-*` নিয়মের চেয়ে বেশি জোর দিতে */\nbody .why-us-section { padding: 0 0 5px; }\nbo"), "{feat}");
        assert!(feat.contains("<div class=\"why-us-section\">\n  <div class=\"why-us-heading\">\n    <h2>why_bet420_title</h2>\n    <p>why_bet420_subtitle</p>\n  </div>\n  <div class=\"why-us-grid\">\n    <div class=\"why-us-card\">\n      <div class=\"why-us-icon\"><i class=\"fas fa-bolt\"></i></div>\n      <div><h3>feature_fast_withdraw</h3><p>feature_fast_withdraw_desc</p></div>\n    </div>\n    <div class=\"why-us-card\">\n      <div class=\"why-us-icon\"><i class=\"fas "), "{feat}");
        assert!(feat.ends_with("_always_here</div></div>\n    </div>\n    <div class=\"trust-badge-item\">\n      <i class=\"fas fa-certificate\"></i>\n      <div><div class=\"label\">trust_licensed</div><div class=\"sub\">Curacao Licensed</div></div>\n    </div>\n    <div class=\"trust-badge-item\">\n      <i class=\"fas fa-bolt\"></i>\n      <div><div class=\"label\">feature_fast_withdraw</div><div class=\"sub\">trust_within_5_min</div></div>\n    </div>\n  </div>\n</div>\n"), "{feat}");
        assert_eq!(r("cards", json!({"loadError": true, "csrfToken": "tok"})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"💳 cw_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  \n",
                "  <p class=\"pm-error\" role=\"alert\">common_cards_load_failed</p>\n",
                "  \n",
                "</div>\n"));
        let cards = r("cards", json!({"csrfToken": "tok\"<", "cards": [{"id": 1, "bank_name": "bKash", "account_number": "01<7>"}, {"id": 2, "bank_name": "Nagad Personal", "account_number": "02"}, {"id": 3, "bank_name": "My Rocket", "account_number": "03"}, {"id": 4, "bank_name": "UPAY", "account_number": "04"}, {"id": 5, "bank_name": "Bank Account", "account_number": "05"}], "cryptoCards": [{"id": 6, "bank_name": "USDT (TRC20)", "account_number": "T<1>"}, {"id": 7, "bank_name": "Tether", "account_number": "T2"}, {"id": 8, "bank_name": "Bitcoin", "account_number": "bc1"}]}));
        assert_eq!(cards.chars().count(), 8313);
        assert!(cards.contains("ewallet_count 5</h3>\n    \n  \n  <ul class=\"pm-list\">\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\"><img class=\"pm-wlogo\" src=\"/images/bkash.png\" alt=\"\"></span>\n      <span class=\"pm-item-main\">bKash<small>01&lt;7&gt;</small></span>\n      <details class=\"pm-del\">\n        <summary class=\"pm-btn pm-btn-danger\" aria-label=\"delete_label\"><i class=\"far fa-trash-can\" aria-hidden=\"true\"></i></summary>\n        <form class=\"pm-del-form\" action=\"/profile/cards/delete/1\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n          <input type=\"hidden\" "), "{cards}");
        assert!(cards.contains("_crypto_count 3</h3>\n    \n  \n  <ul class=\"pm-list\">\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\"><img class=\"pm-wlogo\" src=\"/images/usdt.png\" alt=\"\"></span>\n      <span class=\"pm-item-main\">USDT (TRC20)<small>T&lt;1&gt;</small></span>\n      <details class=\"pm-del\">\n        <summary class=\"pm-btn pm-btn-danger\" aria-label=\"delete_label\"><i class=\"far fa-trash-can\" aria-hidden=\"true\"></i></summary>\n        <form class=\"pm-del-form\" action=\"/profile/cards/delete/6\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n          <input type=\"hid"), "{cards}");
        assert!(cards.contains("er\">delete_label</button>\n        </form>\n      </details>\n    </li>\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\"><i class=\"fas fa-wallet\"></i></span>\n      <span class=\"pm-item-main\">Bank Account<small>05</small></span>\n      <details class=\"pm-del\">\n        <summary class=\"pm-btn pm-btn-danger\" aria-label=\"delete_label\"><i class=\"far fa-trash-can\" aria-hidden=\"true\"></i></summary>\n        <form class=\"pm-del-form\" action=\"/profile/cards/delete/5\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n          <input type=\"hidden\" name=\"_cs"), "{cards}");
        assert!(cards.contains("er\">delete_label</button>\n        </form>\n      </details>\n    </li>\n    \n    <li class=\"pm-item\">\n      <span class=\"pm-item-ico\" aria-hidden=\"true\"><i class=\"fab fa-bitcoin\"></i></span>\n      <span class=\"pm-item-main\">Bitcoin<small>bc1</small></span>\n      <details class=\"pm-del\">\n        <summary class=\"pm-btn pm-btn-danger\" aria-label=\"delete_label\"><i class=\"far fa-trash-can\" aria-hidden=\"true\"></i></summary>\n        <form class=\"pm-del-form\" action=\"/profile/cards/delete/8\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n          <input type=\"hidden\" name=\"_csrf\""), "{cards}");
        assert!(cards.contains("          <button type=\"submit\" class=\"pm-btn pm-btn-danger\">delete_label</button>\n        </form>\n      </details>\n    </li>\n    \n  </ul>\n  \n\n  </div>\n\n  <div data-pm-panel=\"add\" hidden>\n    <h3 class=\"pm-h\">cw_ewallet</h3>\n    <form class=\"pm-form\" action=\"/profile/cards/add\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n      <input type=\"hidden\" name=\"_csrf\" value=\"tok&#34;&lt;\">\n      <input type=\"hidden\" name=\"wallet_kind\" value=\"ewallet\">\n      <label class=\"pm-label\" for=\"pmWalletE\">cw_wallet_type</label>\n      <select class=\"pm-input\" id=\"pmWalletE\" name=\"bank"), "{cards}");
        assert!(cards.contains("bel>\n      <select class=\"pm-input\" id=\"pmWalletC\" name=\"bank_name\" required>\n        <option value=\"USDT (TRC20)\">USDT (TRC20)</option>\n        <option value=\"USDT (BEP20)\">USDT (BEP20)</option>\n        <option value=\"Bitcoin\">Bitcoin</option>\n      </select>\n      <label class=\"pm-label\" for=\"pmAccC\">cw_account_label</label>\n      <input class=\"pm-input\" id=\"pmAccC\" type=\"text\" name=\"account_number\" placeholder=\"cw_account_placeholder\" required>\n      <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">cw_confirm_wallet</button>\n    </form>\n  </div>\n  \n</div>\n"), "{cards}");
        assert!(cards.starts_with("\n\n<div class=\"pm-frag\" data-pm-title=\"💳 cw_title\">\n  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n  \n  <div class=\"pm-tabs\" role=\"tablist\">\n    <button type=\"button\" role=\"tab\" class=\"p"), "{cards}");
        assert!(cards.ends_with("pe=\"text\" name=\"account_number\" placeholder=\"cw_account_placeholder\" required>\n      <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">cw_confirm_wallet</button>\n    </form>\n  </div>\n  \n</div>\n"), "{cards}");
        assert_eq!(r("cards", json!({"cards": null, "cryptoCards": []})), concat!(
                "\n",
                "\n",
                "<div class=\"pm-frag\" data-pm-title=\"💳 cw_title\">\n",
                "  <div class=\"pm-msgs\" data-pm-msgs aria-live=\"polite\"></div>\n",
                "  \n",
                "  <div class=\"pm-tabs\" role=\"tablist\">\n",
                "    <button type=\"button\" role=\"tab\" class=\"pm-on\" aria-selected=\"true\" data-pm-tab=\"list\">cw_title</button>\n",
                "    <button type=\"button\" role=\"tab\" aria-selected=\"false\" data-pm-tab=\"add\">cw_add_new</button>\n",
                "  </div>\n",
                "\n",
                "  <div data-pm-panel=\"list\">\n",
                "    <h3 class=\"pm-h\">cw_ewallet_count 0</h3>\n",
                "    \n",
                "  <p class=\"pm-empty\">cw_empty_ewallet</p>\n",
                "\n",
                "    <h3 class=\"pm-h\">cw_crypto_count 0</h3>\n",
                "    \n",
                "  <p class=\"pm-empty\">cw_empty_wallets</p>\n",
                "\n",
                "  </div>\n",
                "\n",
                "  <div data-pm-panel=\"add\" hidden>\n",
                "    <h3 class=\"pm-h\">cw_ewallet</h3>\n",
                "    <form class=\"pm-form\" action=\"/profile/cards/add\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n",
                "      <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "      <input type=\"hidden\" name=\"wallet_kind\" value=\"ewallet\">\n",
                "      <label class=\"pm-label\" for=\"pmWalletE\">cw_wallet_type</label>\n",
                "      <select class=\"pm-input\" id=\"pmWalletE\" name=\"bank_name\" required>\n",
                "        <option value=\"\" disabled selected>cw_select_ewallet</option>\n",
                "        <option value=\"bKash\">bKash</option>\n",
                "        <option value=\"Nagad\">Nagad</option>\n",
                "        <option value=\"Rocket\">Rocket</option>\n",
                "        <option value=\"Upay\">Upay</option>\n",
                "        <option value=\"Bank Account\">ui_bank_account</option>\n",
                "      </select>\n",
                "      <label class=\"pm-label\" for=\"pmAccE\">cw_account_label</label>\n",
                "      <input class=\"pm-input\" id=\"pmAccE\" type=\"text\" name=\"account_number\" placeholder=\"cw_account_placeholder\" required>\n",
                "      <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">cw_confirm_wallet</button>\n",
                "    </form>\n",
                "\n",
                "    <h3 class=\"pm-h\">cw_crypto</h3>\n",
                "    <form class=\"pm-form\" action=\"/profile/cards/add\" method=\"POST\" data-pm-form data-pm-reload=\"cards\">\n",
                "      <input type=\"hidden\" name=\"_csrf\" value=\"\">\n",
                "      <input type=\"hidden\" name=\"wallet_kind\" value=\"crypto\">\n",
                "      <label class=\"pm-label\" for=\"pmWalletC\">cw_wallet_type</label>\n",
                "      <select class=\"pm-input\" id=\"pmWalletC\" name=\"bank_name\" required>\n",
                "        <option value=\"USDT (TRC20)\">USDT (TRC20)</option>\n",
                "        <option value=\"USDT (BEP20)\">USDT (BEP20)</option>\n",
                "        <option value=\"Bitcoin\">Bitcoin</option>\n",
                "      </select>\n",
                "      <label class=\"pm-label\" for=\"pmAccC\">cw_account_label</label>\n",
                "      <input class=\"pm-input\" id=\"pmAccC\" type=\"text\" name=\"account_number\" placeholder=\"cw_account_placeholder\" required>\n",
                "      <button type=\"submit\" class=\"pm-btn pm-btn-gold pm-wide\">cw_confirm_wallet</button>\n",
                "    </form>\n",
                "  </div>\n",
                "  \n",
                "</div>\n"));
        for p in ["profile/modals/responsible", "agent/partials-statement", "admin/partials/ui/filter-bar",
                  "profile/modals/vip", "partials/home-hub-css", "admin/partials/ui/form-field",
                  "profile/modals/loyalty", "admin/partials/sms-health", "partials/home-features",
                  "profile/modals/cards"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }


    #[test]
    fn parity_batch5() {
        assert_eq!(r("load-error", json!({})), "");
        assert!(r("load-error", json!({"loadError":true})).contains("admin_load_error_part1 <u>admin_load_error_part2</u>admin_load_error_part3"));
        assert_eq!(r("kpi-card", json!({"kpiLabel":"L","kpiValue":0})),
            "<div class=\"ui-card ui-kpi\">\n  <div class=\"ui-kpi__top\">\n    <span class=\"ui-kpi__label\">L</span>\n    \n  </div>\n  <div class=\"ui-kpi__value\" data-countup=\"0\" data-countup-format=\"int\">0</div>\n  <div class=\"ui-kpi__meta\">\n    \n    \n  </div>\n  \n  \n</div>\n");
        let kpi = r("kpi-card", json!({"kpiLabel":"L<x>","kpiValue":1234.5,"kpiFormat":"money","kpiSub":"S","kpiDelta":-2.34,"kpiDeltaInvert":true,"kpiSpark":[1,3,2],"kpiIcon":"fa-coins","kpiIconTone":"gold","kpiHero":true,"kpiHref":"/x?a=1&b=2"}));
        assert!(kpi.contains("ui-kpi--hero") && kpi.contains("L&lt;x&gt;") && kpi.contains("ui-kpi__delta--up") && kpi.contains("↓</span> 2.3%") && kpi.contains("ui-kpi__spark") && kpi.contains("href=\"/x?a=1&amp;b=2\""), "{kpi}");
        let open = r("auth-shell", json!({"part":"open","authTitle":"T<x>","authIcon":"fa-check","authTone":"success","authHeading":"H","authText":"Txt","authWide":true,"assetVersion":"v1","csrfToken":"c\"","lang":"en"}));
        assert!(open.starts_with("<!DOCTYPE html>\n<html lang=\"en\"") && open.contains("<title>T&lt;x&gt;</title>") && open.contains("content=\"c&#34;\"") && open.ends_with("<p class=\"adm-auth__text\">Txt</p>\n      </div>\n"), "{open}");
        let close = r("auth-shell", json!({"part":"close","authScripts":["/a.js","/b.js"],"assetVersion":"v1"}));
        assert!(close.starts_with("    </section>\n") && close.contains("<script src=\"/a.js\"></script>\n  <script src=\"/b.js\"></script>\n</body>\n</html>\n"), "{close}");
        let top = r("topbar", json!({"adminCrumbs":[{"label":"A","href":"/a"},{"label":"B"}],"user":{"username":"mahmud hasan"}, "__canHealth": false}));
        assert!(top.contains("<li><a href=\"/a\">A</a></li>") && top.contains("<li aria-current=\"page\">B</li>") && top.contains("role=\"img\"") && top.contains(">MH</span>"), "{top}");
        for p in ["admin/partials/load-error", "admin/partials/ui/kpi-card", "admin/partials/auth-shell", "admin/partials/topbar"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_batch6() {
        let out = r("admin-logout-confirm", json!({"csrfToken":"x\""}));
        assert!(out.contains("value=\"x&#34;\"") && out.contains("admin_logout_confirm_button") && out.ends_with("</html>\n\n"), "{out}");
        let out = r("admin-2fa-confirm", json!({"error":"<e>","next":"/admin/x"}));
        assert!(out.contains("&lt;e&gt;") && out.contains("value=\"/admin/x\""), "{out}");
        let out = r("admin-2fa-backup-codes", json!({"codes":["a<b","c"]}));
        assert!(out.contains("<li>a&lt;b</li><li>c</li>") && out.contains("admin-2fa-backup-codes.js"), "{out}");
        let out = r("agent-login", json!({"code":"A1","username":"u\"","error":null}));
        assert!(out.contains("action=\"/ag/A1/login\"") && out.contains("value=\"u&#34;\"") && !out.contains("ui-alert--danger"), "{out}");
        let out = r("agent-user-login", json!({"code":"P1","username":"u"}));
        assert!(out.contains("action=\"/p/P1/login\"") && out.contains("id=\"puUser\""), "{out}");
        let out = r("agent-2fa", json!({"code":"A1","setup":{"qrDataUrl":"data:x","base32":"SECRET"}}));
        assert!(out.contains("agent_2fa_setup_text") && out.contains("data-totp-secret>SECRET<"), "{out}");
        for p in ["admin/logout-confirm", "admin/2fa-confirm", "admin/2fa-backup-codes", "agent/login", "agent/2fa", "agent/user-login"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_head() {
        let out = r("head", json!({"title":"T<x>","assetVersion":"v1","currentPath":"/profile","cspNonce":"n","user":{"id":1},"success":["ok"]}));
        assert!(out.starts_with("<!DOCTYPE html>\n<html lang=\"bn\">") && out.contains("<title>T&lt;x&gt;</title>") && out.contains("noindex, nofollow") && out.contains("socket-client.js") && out.contains("data-auth=\"1\""), "{out}");
        let out = r("head", json!({"currentPath":"/","lang":"en"}));
        assert!(!out.contains("noindex") && !out.contains("socket-client") && out.contains("en_US") && out.contains("data-auth=\"0\""), "{out}");
        assert!(name_for_path("/app/views/partials/head.ejs").is_some());
    }

    #[test]
    fn parity_bottom_nav() {
        let out = r("bottom-nav", json!({"currentPage":"promotion","user":{"id":1},"cspNonce":"n"}));
        assert!(out.contains("pub-nav-promo active") && out.contains("pub-reward-count") && out.contains("nav_home"), "{out}");
        let out = r("bottom-nav", json!({"currentPage":"games","isAgentUser":true,"user":{"id":1}}));
        assert!(out.contains("/games\" class=\"pub-nav-item active\"") && !out.contains("data-reward-total") && !out.contains("nav_invite"), "{out}");
        assert!(name_for_path("/app/views/partials/bottom-nav.ejs").is_some());
    }

    #[test]
    fn parity_batch7() {
        let out = r("games-launch-go", json!({"gameName":"G<x>","url":"https://x/?a=1&b=2","cspNonce":"n"}));
        assert!(out.contains("G&lt;x&gt;") && out.contains("href=\"https://x/?a=1&amp;b=2\"") && out.ends_with("</html>\n"), "{out}");
        let out = r("games-launch-confirm", json!({"gameName":"G","action":"/go","auto":true,"csrfToken":"c","backHref":"/games"}));
        assert!(out.contains("data-auto=\"1\"") && out.contains("game-launch.js"), "{out}");
        let out = r("profile-claim-center", json!({"currentPage":"promotion"}));
        assert!(out.contains("cc_egg_name") && out.contains("data-reward-modal=\"wheel\"") && out.contains("pub-bottom-nav") && out.ends_with("</body></html>\n"), "{out}");
        for p in ["games/launch-go", "games/launch-confirm", "profile/claim-center"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_batch_e1() {
        for (name, key) in [("rules", "rules_page_title"), ("privacy", "privacy_page_title"), ("terms", "terms_page_title")] {
            let out = r(name, json!({"cspNonce":"n","siteName":"Bet420"}));
            assert!(out.starts_with("<!DOCTYPE html>") && out.contains(key) && out.contains("side-menu") && out.contains("pub-bottom-nav"), "{name}: {out}");
        }
        assert!(r("privacy", json!({})).ends_with("</html>\n"));
        let out = r("app-update", json!({"release":{"version":"1<2"}}));
        assert!(out.contains("href=\"/app/bet420.apk?v=1&lt;2\"") && out.contains("aps-h") && out.ends_with("</body></html>\n"), "{out}");
        let out = r("app-update", json!({"release":null}));
        assert!(out.contains("aria-disabled=\"true\"") && out.contains("app_coming_soon"), "{out}");
        let out = r("reset-password", json!({"token":"a\"b","success":["ok"],"error":[]}));
        assert!(out.contains("action=\"/reset-password/a&#34;b\"") && out.contains("alert-success"), "{out}");
        let out = r("navbar", json!({"lang":"en","currentPage":"home","siteName":"Bet420","user":{"username":"rahim","coins":1234567.89,"role":"admin"},"communityLinks":{"telegram":"https://t.me/x"}}));
        assert!(out.contains(">R</a>") && out.contains("1,234,567.89") && out.contains("href=\"/admin\"") && out.contains("https://t.me/x") && out.contains("nav-balance-box"), "{out}");
        let out = r("navbar", json!({"lang":"bn","currentPage":"rules","isAgentUser":true,"features":{"deposit":false},"user":{"username":"x","coins":50.5,"avatar":"/a.png","role":"user"}}));
        assert!(out.contains("data-sm-avatar=\"/a.png\"") && !out.contains("nav-balance-box") && !out.contains("sm-btn\" href=\"/payment/deposit"), "{out}");
        let out = r("navbar", json!({"lang":"bn"}));
        assert!(out.contains("href=\"/login\"") && out.contains("href=\"/register\""), "{out}");
        for p in ["partials/navbar", "rules", "privacy", "terms", "app/update", "reset-password"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_batch_e2() {
        // admin-layout/sidebar + ৫টা admin পেজ; __resolved/__palette shim থেকে আসে
        let resolved = json!({"current": {"group": {"id": "security"}, "item": {"id": "roles"}, "tab": {"labelKey": "anav_tab_user_roles"}},
            "tabs": [{"href": "/admin/roles", "label": "Roles", "active": false}, {"href": "/admin/user-roles", "label": "User roles", "icon": "fa-user-tag", "active": true}],
            "breadcrumb": [{"label": "Security"}, {"label": "Roles", "href": "/admin/roles"}, {"label": "User roles"}],
            "title": "Roles & <Admins>", "desc": "Desc"});
        let base = json!({"assetVersion": "v9", "csrfToken": "c\"", "lang": "bn",
            "user": {"username": "Mahmud <Admin>"}, "success": ["ok"], "error": [],
            "adminNav": [{"id": "security", "labelKey": "anav_g_security", "icon": "fa-shield-halved",
                "items": [{"id": "roles", "href": "/admin/roles", "labelKey": "anav_roles", "icon": "fa-user-shield"}]}],
            "adminIsSuperAdmin": true, "__resolved": resolved, "__resolvedClose": resolved,
            "__palette": {"items": [], "actions": [], "canSearchUsers": true, "canSearchTx": true}});
        let with = |extra: Value| { let mut b = base.clone();
            for (k, v) in extra.as_object().unwrap() { b[k] = v.clone(); } b };
        let out = r("admin-legacy-admins", with(json!({"users": [{"id": 7, "username": "a<b", "email": null, "phone": "01\"2"}],
            "roles": [{"key": "super_admin", "name": "Super"}, {"key": "clerk&", "name": "Clerk <One>"}]})));
        assert!(out.starts_with("\n<!DOCTYPE html>") && out.contains("data-page=\"legacy-admins\"")
            && out.contains("<td>a&lt;b</td><td>-</td><td>01&quot;2</td>")
            && out.contains("<option value=\"clerk&amp;\">Clerk &lt;One&gt;</option>")
            && !out.contains(">Super</option>") && out.ends_with("</html>\n\n"), "{out}");
        let out = r("admin-user-roles", with(json!({"users": [{"id": 8, "username": "a'b", "email": null, "role_key": null}],
            "roles": [{"key": "clerk", "name": "Clerk"}], "search": "a\"<q"})));
        assert!(out.contains("value=\"a&quot;&lt;q\"") && out.contains("<td class=\"\">a&#39;b</td>")
            && out.contains("<option value=\"clerk\" >Clerk</option>"), "{out}");
        let out = r("admin-telegram-link", with(json!({"current": "123<45"})));
        assert!(out.contains("value=\"123&lt;45\"") && out.contains("action=\"/admin/telegram/my-link\""), "{out}");
        let out = r("admin-cron-job-logs", with(json!({"job": {"label": "Daily <Job>", "description": "D"},
            "logs": [{"status": "success", "attempts": 1, "duration_ms": 250, "triggered_by": "cron",
                "message": "ok", "started_at": "2026-01-01T00:00:00.000Z", "finished_at": null}]})));
        assert!(out.contains("Daily &lt;Job&gt; —") && out.contains("ui-badge--success")
            && out.contains("১/১/২০২৬, ১২:০০:০০ AM") && out.contains("<td class=\"dz44-3\">—</td>"), "{out}");
        let out = r("admin-2fa-verify", json!({"error": "bad <code>", "username": "m&m", "assetVersion": "v9"}));
        assert!(out.contains("bad &lt;code&gt;") && out.contains("id=\"totpForm\"")
            && out.contains("admin-2fa-verify.js") && out.ends_with("</html>\n\n"), "{out}");
        let out = r("admin-layout", with(json!({"part": "close"})));
        assert!(out.starts_with("            </main>") && out.ends_with("</html>\n"), "{out}");
        for p in ["admin/partials/admin-layout", "admin/partials/sidebar", "admin/telegram-link",
                  "admin/legacy-admins", "admin/cron-job-logs", "admin/user-roles", "admin/2fa-verify"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_batch_e3() {
        let out = r("extra-faq", json!({"cspNonce":"n","currentPage":"faq"}));
        assert!(out.contains("faq_heading") && out.contains("side-menu") && out.contains("pub-bottom-nav") && out.ends_with("</nav>\n\n\n"), "{}", &out[out.len().saturating_sub(200)..]);
        let out = r("tickets-index", json!({"events":[{"id":3,"title":"F<x>","competition":"Cup","venue":"Dhaka","event_date":"2027-05-01T18:30:00.000Z","banner_url":"/b.png","min_price":"1500.5","available":42}]}));
        assert!(out.contains("F&lt;x&gt;") && out.contains("Cup · Dhaka") && out.contains("01/05/2027, 18:30:00") && out.contains("1,500.5+") && out.contains("42 tickets_available"), "{out}");
        assert!(r("tickets-index", json!({"events":[]})).contains("tickets_no_events"));
        let out = r("profile-feedback-page", json!({"success":["ok"],"user":{"username":"zoya","coins":50}}));
        assert!(out.contains("fb_page_title") && out.contains("alert-success") && out.contains("profile-feedback.js"), "{out}");
        let out = r("profile-app-download-page", json!({"release":{"version":"1.2"}}));
        assert!(out.contains("/app/bet420.apk?v=1.2") && out.contains("app_android_title"), "{out}");
        assert!(r("profile-app-download-page", json!({"release":null})).contains("app_coming_soon"));
        let out = r("news-detail", json!({"article":{"title":"T<x>","content":"a<b>\n\"q\"","author":"A","views":5,"created_at":"2026-12-01T10:20:30.000Z","sport":"cricket"},"related":[{"id":2,"title":"R","created_at":"2026-11-02T00:00:00.000Z"}]}));
        assert!(out.contains("T&lt;x&gt;") && out.contains("a&lt;b&gt;<br>&quot;q&quot;") && out.contains("12/1/2026") && out.contains("href=\"/news/2\""), "{out}");
        let out = r("admin-role-edit", json!({"user":{"username":"boss"},"adminNav":[],"adminFullPath":"/admin/roles/1","role":{"id":1,"key":"super_admin","name":"Super <A>","description":"d","is_system":true,"permissions":{}},"permissionGroups":{"Users":[{"key":"users_view","label":"View"}]}}));
        assert!(out.starts_with("\n<!DOCTYPE html>") && out.contains("Super &lt;A&gt;") && out.contains("are_super_note") && out.contains("name=\"perm_users_view\" checked disabled") && out.ends_with("</html>\n\n"), "{}", &out[..200]);
        for p in ["extra/faq", "tickets/index", "profile/feedback", "admin/role-edit", "profile/app-download", "news-detail"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_batch_next() {
        let out = r("admin-activity", json!({"filters":{"q":"a<b","action_type":"login"},"actionTypes":["login","edit"],
            "logs":[{"admin_username":"boss","action_type":"login","details":"d<x>","created_at":"2026-01-01T00:00:00.000Z","ip_address":"1.2.3.4"}]}));
        assert!(out.contains("value=\"a&lt;b\"") && out.contains("<option value=\"login\" selected>login</option>")
            && out.contains("@boss") && out.contains("· 1.2.3.4") && out.ends_with("</html>\n\n"), "{out}");
        let out = r("admin-news", json!({"newsList":[{"id":3,"title":"T<x>","sport":null,"views":0,"created_at":null,"content":"c","image_url":null}]}));
        assert!(out.contains("T&lt;x&gt;") && out.contains("anw_general · 0 anw_views · —") && out.contains("/admin/news/3/delete"), "{out}");
        let out = r("admin-promotions", json!({"promotions":[{"id":2,"title":null,"image_url":"/i.png","position":1,"active":true}]}));
        assert!(out.contains("apr_no_title") && out.contains("ui-btn--soft-success"), "{out}");
        let out = r("admin-withdrawal-window", json!({"state":{"open":false,"nowText":"10:00","timezone":"Asia/Dhaka","reopensAtText":"23:00"},"config":null,"csrfToken":"c"}));
        assert!(out.contains("ww-closed") && out.contains("value=\"auto\" checked") && out.contains("value=\"23:00\""), "{out}");
        let out = r("admin-vip-history", json!({"lang":"en","page":1,
            "rewardHistory":{"total":1,"totalPages":2,"rows":[{"username":"u","vip_level":2,"reward_type":"cash","amount":1500,"description":"d","created_at":"2026-01-01T00:00:00.000Z"}]},
            "upgradeHistory":{"total":0,"rows":[]}}));
        assert!(out.contains("+1,500") && out.contains("01/01/2026, 00:00:00") && out.contains("is-current"), "{out}");
        let out = r("admin-queues", json!({"health":{"redisConnected":false,"queues":[{"name":"mail-queue","paused":true,"counts":{"waiting":1}}]},
            "deadLetterJobs":[{"id":9,"queue_name":"mail","job_name":"send","job_data":{"a":1},"failed_reason":"x","attempts_made":3,"created_at":"2026-01-01T00:00:00.000Z"}]}));
        assert!(out.contains("mail queue") && out.contains("{&#34;a&#34;:1}") && out.contains("data-dlq-retry=\"9\""), "{out}");
        let out = r("admin-bonuses", json!({"stats":{"active":1},"bonuses":[{"id":4,"username":"u","bonus_type":"deposit","bonus_amount":100,"status":"active","created_at":null}]}));
        assert!(out.contains("/admin/bonuses/4/cancel") && out.contains("0/0 · 0/0"), "{out}");
        let out = r("admin-login", json!({"error":"bad <x>","username":"boss"}));
        assert!(out.contains("bad &lt;x&gt;") && out.contains("value=\"boss\"") && out.contains("admin-login.js"), "{out}");
        let out = r("admin-2fa-setup", json!({"alreadyEnabled":false,"qrDataUrl":"data:x","base32":"SECRET","csrfToken":"c"}));
        assert!(out.contains("data:x") && out.contains("SECRET") && out.contains("/admin/2fa/setup/verify"), "{out}");
        assert!(r("admin-2fa-setup", json!({"alreadyEnabled":true,"csrfToken":"c"})).contains("/admin/2fa/disable"));
        let out = r("forgot-password", json!({"cspNonce":"n","formRenderedAt":123,"captcha":{"question":"2+2?"}}));
        assert!(out.contains("value=\"123\"") && out.contains("2+2?") && out.contains("dz87-1"), "{out}");
        let out = r("tickets-my-tickets", json!({"orders":[{"title":"Match","venue":"Dhaka","event_date":"2027-05-01T18:30:00.000Z","category_name":"VIP","qty":2,"total":3000,"order_ref":"R1","status":"paid","tickets":[{"qr":"/q.png","code":"C1","status":"used"}]}]}));
        assert!(out.contains("01/05/2027, 18:30:00") && out.contains("3,000") && out.contains("mt-used"), "{out}");
        let out = r("games-play", json!({"game":{"name":"Slots <X>"},"mode":"demo","launchUrl":"https://x.test/?a=1&b=2"}));
        assert!(out.contains("Slots &lt;X&gt;") && out.contains("DEMO") && out.contains("a=1&amp;b=2"), "{out}");
        for p in ["admin/activity", "admin/news", "admin/promotions", "admin/withdrawal-window", "admin/vip-history",
                  "admin/queues", "admin/bonuses", "admin/login", "admin/2fa-setup", "forgot-password",
                  "tickets/my-tickets", "games/play"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
    #[test]
    fn parity_batch16() {
        let out = r("reset-support", json!({"cspNonce":"n","identifier":"u<x>","support":{"whatsapp":"8801","telegramUrl":"https://t.me/x"}}));
        assert!(out.contains("https://wa.me/8801?text=") && out.contains("rs-tg") && out.contains("u&lt;x&gt;"), "{out}");
        let out = r("reset-password-code", json!({"cspNonce":"n","identifier":"u","ttlMinutes":10}));
        assert!(out.contains("rpc-code") && out.contains("/reset-password/code") && out.contains("rs-box"), "{out}");
        let out = r("lobby-banner", json!({"cspNonce":"n","kind":"sports","g":{"provider":"p 1","provider_game_id":"g/2","name":"G","suspended":false}}));
        assert!(out.contains("/games/launch/p%201/g%2F2") && out.contains("lb--sports") && out.contains("football.webp"), "{out}");
        assert!(r("lobby-banner", json!({"kind":"esports","g":{"suspended":true}})).contains("is-off"));
        let out = r("home-popups", json!({"cspNonce":"n","lang":"en","activeAnnouncements":[{"type":"inapp","title_en":"Hi","message_en":"M"}],"appPopup":{"show":true,"bonus":1000,"claim":true}}));
        assert!(out.contains("data-ready") && out.contains(">Hi<") && out.contains("hp_app_amount") && out.contains("\"claim\":true"), "{out}");
        let out = r("profile-transactions", json!({"lang":"en","transactions":[{"type":"deposit","description":"d","created_at":"2026-01-02T00:00:00.000Z","amount":1500}]}));
        assert!(out.contains("1/2/2026") && out.contains("+1,500") && out.contains("#10b981"), "{out}");
        let out = r("tickets-checkout", json!({"order":{"title":"T","category_name":"VIP","qty":2,"unit_price":500,"total":1000,"status":"reserved","reserved_until":"2026-01-02T03:04:05.000Z"},"balance":100,"csrfToken":"c"}));
        assert!(out.contains("1,000") && out.contains("disabled") && out.contains("03:04:05"), "{out}");
        let out = r("tickets-event", json!({"event":{"title":"T","venue":"V","city":"Dhaka","event_date":"2026-01-02T03:04:05.000Z"},"categories":[{"id":3,"name":"VIP","price":500,"available":0,"max_per_user":4}],"reservationMinutes":10,"user":{"id":1}}));
        assert!(out.contains("V, Dhaka") && out.contains("02/01/2026, 03:04:05") && out.contains("disabled"), "{out}");
        let out = r("agent-account", json!({"lang":"en","me":{"username":"u","coins":123456.5},"totals":{"given":100,"taken":50},"tx":[{"type":"agent_credit","amount":25,"created_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("1,23,456.50") && out.contains("+25.00") && out.contains("02/01/2026, 03:04:05"), "{out}");
        let out = r("admin-tournaments", json!({"stats":{"total":2},"tournaments":[{"id":5,"name":"Cup","sport":"football","entry_fee":100,"prize_pool":1000,"participant_count":3,"max_participants":10,"status":"live"}]}));
        assert!(out.contains("/admin/tournaments/5/status") && out.contains("selected"), "{out}");
        let out = r("admin-stuck-rounds", json!({"result":{"hours":6,"count":1,"totalStake":500,"unmatchable":1,"rounds":[{"userId":7,"provider":"p","roundId":"r<1","stake":50,"stuckSeconds":3661}]}}));
        assert!(out.contains("r&lt;1") && out.contains("1h 01m") && out.contains("ui-badge--danger"), "{out}");
        let out = r("admin-reports", json!({"from":"2026-01-01","to":"2026-01-31","deposits":{"total":1000,"cnt":2},"withdrawals":{"total":400,"cnt":1},"netRevenue":600,"bets":{"cnt":9},"newUsers":3,"ggrTrend":[{"day":"2026-01-05","ggr":12.5}],"userTrend":[{"day":"2026-01-05","count":2}]}));
        assert!(out.contains("Jan 5") && out.contains("12.5") && out.contains("u-success"), "{out}");
        let out = r("admin-bot-ip-rules", json!({"rules":[{"ip":"1.2.3.4","type":"block","reason":"x","created_by":"boss","created_at":"2026-01-02T00:00:00.000Z"}]}));
        assert!(out.contains("1/2/2026, 6:00:00 AM") && out.contains("/remove"), "{out}");
        let out = r("admin-roles-matrix", json!({"permissionGroups":{"g":[{"key":"users_view","label":"View"}]},"roles":[{"id":1,"name":"Admin","key":"admin","permissions":{"users_view":true}}]}));
        assert!(out.contains("value=\"users_view\"") && out.contains("✅"), "{out}");
        let out = r("admin-notifications", json!({"totalUsers":10,"history":[{"title":"T","message":"M","type":"info","recipient_count":5,"admin_username":"boss","created_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains(">T<") && out.contains("1/2/2026, 3:04:05 AM"), "{out}");
        let out = r("admin-roles", json!({"roles":[{"id":2,"name":"Mod","key":"mod","description":"d","user_count":3,"is_system":false}]}));
        assert!(out.contains("/admin/roles/2/delete") && out.contains("Mod (Copy)"), "{out}");
        let out = r("admin-support", json!({"tickets":[{"userId":7,"username":"u<x>","status":"Open","lastMessage":"hi"}],"openCount":1,"total":1,"page":2,"totalPages":3,"search":"a b"}));
        assert!(out.contains("data-ticket-id=\"7\"") && out.contains("u&lt;x&gt;") && out.contains("page=1&search=a%20b"), "{out}");
        for p in ["partials/reset-support", "reset-password-code", "partials/lobby-banner", "partials/home-popups",
                  "profile/transactions", "tickets/checkout", "tickets/event", "agent/account", "admin/tournaments",
                  "admin/stuck-rounds", "admin/reports", "admin/bot-ip-rules", "admin/roles-matrix",
                  "admin/notifications", "admin/roles", "admin/support"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
    #[test]
    fn parity_batch_night5() {
        let out = r("admin-audit-logs", json!({"total":2,"page":2,"totalPages":3,"filters":{"q":"a<b","category":"auth"},
            "riskCounts":{"low":1,"critical":2},"categories":["auth"],"riskLevels":["high"],
            "categoryCounts":[{"category":"auth","count":5}],
            "logs":[{"id":7,"created_at":"2026-01-02T03:04:05.000Z","actor_type":"admin","actor_username":"boss<x>",
            "action":"login","category":"auth","status":"failure","risk_level":"high","ip_address":"1.2.3.4","location":"Dhaka"}]}));
        assert!(out.contains("data-log-detail=\"7\"") && out.contains("boss&lt;x&gt;") && out.contains("FAILURE")
            && out.contains("Jan 2, 2026, 3:04:05 AM") && out.contains("value=\"a&lt;b\"")
            && out.contains("/admin/audit-logs?page=1&") && out.contains("audit-i18n"), "{out}");
        let out = r("admin-fraud-monitoring", json!({"dashStats":{"riskByLevel":{"high":3},"statusCounts":{"reviewed":2,"dismissed":1},
            "avgOpenRiskScore":55,"topSignals":[{"type":"shared_ip","count":4}],
            "topUsers":[{"user_id":9,"username":"u<x>","max_score":80,"flag_count":2,"last_flag_at":"2026-01-02T03:04:05.000Z"}],
            "trend":[{"day":"2026-01-02T00:00:00.000Z","count":6}]}}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("Jan 2, 3:04 AM") && out.contains("frm_shared_ip")
            && out.contains(">3<") && out.contains("title=\"Jan 2: 6\""), "{out}");
        let out = r("admin-password-resets", json!({"total":1,"page":1,"totalPages":1,"ttlMinutes":30,
            "canEdit":true,"canReveal":true,"canEditSettings":true,"csrfToken":"tok",
            "filters":{"status":"pending","q":""},
            "rows":[{"id":3,"user_id":8,"username":"u<x>","phone":"017","status":"pending","attempts":1,
            "created_at":"2026-01-02T03:04:05.000Z","expires_at":"2999-01-02T03:04:05.000Z","requested_ip":"1.1.1.1"}],
            "revealed":{"username":"u<x>","code":"123456","expiresAt":"2999-01-02T03:04:05.000Z","phone":"017","waUrl":"https://wa.me/017"}}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("/admin/password-resets/3/reveal")
            && out.contains("123456") && out.contains("https://wa.me/017") && out.contains("02 Jan, 09:04"), "{out}");
        let out = r("admin-security-overview", json!({"stats":{"totalUsers":1000,"emailUsers":800,"emailVerified":700,
            "pinConfigured":500,"pinLocked":2,"activeSessions":40,"newDeviceLogins7d":3},
            "recentLogs":[{"admin_username":"boss<x>","admin_id":1,"action_type":"2FA_ENABLED","details":"d",
            "ip_address":"1.2.3.4","created_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("@boss&lt;x&gt;") && out.contains("1,000") && out.contains("100 not verified")
            && out.contains("Jan 2, 2026, 3:04 AM"), "{out}");
        let out = r("admin-sms-deposit", json!({"csrfToken":"tok","pairCode":{"name":"Phone<x>","code":"ABC123","expiresAt":"2026-01-02T03:04:05.000Z"},
            "data":{"devices":[{"id":1,"name":"Dev<x>","status":"active","silent":false,"last_seen_at":"2026-01-02T03:04:05.000Z",
            "battery":80,"charging":true,"sims":[{"id":5,"slot":0,"label":"GP"}],"queue_count":0,"app_version":"1.0","permissions_ok":true}],
            "accounts":[{"id":2,"provider":"bkash","account_number":"017<x>","mode":"on","hold":false,"sim_ok":true,
            "method_ok":true,"account_type":"personal","device_name":"Dev","sims":[{"id":5,"label":"GP"}],"sim_id":5,"sim_slot":0,
            "balance":1234.5,"last_sms_at":"2026-01-02T03:04:05.000Z","waiting":1}],
            "methods":[{"id":3,"method":"bkash","account_number":"017","account_type":"personal"}],
            "gatePinSet":true,"formats":[],"unknown":[],"recent":[{"provider":"bkash","kind":"in","amount":500,
            "status":"used","phone_time":"2026-01-02T03:04:05.000Z","trx_key":"TX<x>","prev_balance":100,"balance":600,
            "balance_ok":true,"auto_approved_at":"2026-01-02T03:04:05.000Z","matched_request_id":42}],
            "cfg":{"max_per_deposit":1000,"max_user_day":5000,"max_total_day":9000,"senders":{"bkash":["bKash"]}},
            "providers":["bkash"]}}));
        assert!(out.contains("Dev&lt;x&gt;") && out.contains("017&lt;x&gt;") && out.contains("৳1,234.50")
            && out.contains("02 Jan, 09:04:05") && out.contains("TX&lt;x&gt;") && out.contains("value=\"1|5\""), "{out}");
        let out = r("admin-system-diagnostics", json!({"lang":"en","result":{"overall":"warning",
            "timestamp":"2026-01-02T03:04:05.000Z","checks":{
            "database":{"status":"healthy","message":"ok<x>","responseTimeMs":12},
            "disk":{"status":"warning","message":"full","usedPercent":90},
            "uptime":{"message":"3 days","startedAt":"2026-01-01T00:00:00.000Z"}}}}));
        // source escapeHtml only escapes ' — <x> stays raw, faithful to template
        assert!(out.contains("PostgreSQL") && out.contains("ok<x>") && out.contains("12ms")
            && out.contains("Warning") && out.contains("1/2/2026, 3:04:05 AM"), "{out}");
        let out = r("admin-telegram", json!({"saved":true,"categories":["deposits"],
            "categoryLabels":{"deposits":"Dep<x>"},
            "status":{"active":true,"enabled":true,"tokenSet":true,"tokenMasked":"123:AA<x>","tokenSource":"database",
            "chatId":"-100","chatIdSource":"env","webhookSecretSet":true,"encryptionAvailable":true,
            "categories":{"deposits":true},"lastTestAt":"2026-01-02T03:04:05.000Z","lastTestStatus":"success","lastTestBot":"@bot"}}));
        assert!(out.contains("123:AA&lt;x&gt;") && out.contains("Dep&lt;x&gt;") && out.contains("02/01/2026, 03:04:05")
            && out.contains("categories[deposits]"), "{out}");
        let out = r("admin-withdrawals", json!({"pendingCount":1,"pendingTotal":1500,
            "pendingWithdrawals":[{"id":4,"user_id":8,"username":"u<x>","amount":1500,"method":"bkash",
            "account_number":"017","status":"pending","created_at":"2026-01-02T03:04:05.000Z"}],
            "recentWithdrawals":[{"id":5,"user_id":8,"username":"u","amount":200,"method":"nagad",
            "account_number":"018","status":"approved","created_at":"2026-01-02T03:04:05.000Z"}]}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("৳ 1,500") && out.contains("data-withdrawal-approve=\"4\"")
            && out.contains("Jan 2, 2026 3:04 AM") && out.contains("Paid"), "{out}");
        let out = r("login", json!({"siteName":"Bet<x>420","formRenderedAt":123,"captcha":{"question":"2+2?"}}));
        assert!(out.contains("Bet&lt;x&gt;420") && out.contains("id=\"loginForm\"") && out.contains("2+2?")
            && out.contains("/auth/google") && out.contains("loginConfig"), "{out}");
        assert!(!r("login", json!({"inApp":true})).contains("/auth/google"));
        let out = r("match-detail", json!({"cspNonce":"n","user":{"role":"admin"},"minBet":10,"maxBet":1000,
            "match":{"id":7,"league":"League<x>","sport":"football","status":"live","teams":["A<x>","B"],
            "score_a":"1","score_b":"0"},
            "marketView":{"tabs":[{"id":"all","label":"All"}],
            "markets":[{"id":1,"category":"main","popular":true,"type":"match_odds","name":"Winner","status":"open",
            "runners":[{"key":"a","label":"A<x>","odd":1.85,"lay":1.9,"backSize":2500,"laySize":500,"status":"open"},
            {"key":"b","label":"B","odd":2.1,"status":"suspended"}]}]}}));
        assert!(out.contains("A&lt;x&gt;") && out.contains("md-badge-live") && out.contains("data-odd=\"1.85\"")
            && out.contains("2.5k") && out.contains("runner-suspended") && out.contains("\"matchId\":7"), "{out}");
        let out = r("payment-admin-payment-methods", json!({"methods":[{"id":3,"method":"bkash",
            "account_number":"017<x>","account_name":"Boss","account_type":"personal","status":"active"}],
            "methodKeys":["bkash","nagad"],"accountTypes":["personal","agent"],"success":["done<x>"]}));
        assert!(out.contains("017&lt;x&gt;") && out.contains("done&lt;x&gt;")
            && out.contains("/payment/admin/payment-methods/3/update") && out.contains("selected"), "{out}");
        let out = r("profile-referral", json!({"cspNonce":"n","lang":"en","baseUrl":"https://x",
            "user":{"referral_code":"REF1"},
            "share":{"link":"https://x/r/REF1","whatsapp":"https://wa","telegram":"https://tg","facebook":"https://fb","messenger":"https://ms"},
            "funnel":{"clicks":10,"signups":4,"deposits":2},
            "stats":{"totalEarnings":1500,"totalReferrals":4,"successfulReferrals":2,"pendingReferrals":1,
            "nextStep":{"state":"up","needDeposit":500,"bonus":100},
            "program":{"mode":"slab","slabs":[{"min":100,"max":null,"amount":50}],"minDeposit":100,
            "turnover":{"sports":2,"casino":3}},
            "team":[{"username":"u<x>","created_at":"2026-01-02T00:00:00.000Z","signup_bonus_paid":true}],
            "history":[{"reason":"signup","from_username":"u<x>","created_at":"2026-01-02T00:00:00.000Z","amount":50}]}}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("1,500") && out.contains("https://x/r/REF1")
            && out.contains("1/2/2026") && out.contains("REF1"), "{out}");
        let out = r("profile-support", json!({"cspNonce":"n<x>"}));
        assert!(out.contains("sh-wrap") && out.contains("nonce=\"n&lt;x&gt;\"") && out.contains("/profile/feedback"), "{out}");
        let out = r("sports-index", json!({"cspNonce":"n","currentPage":"football","features":{"tournaments":true}}));
        // partials-footer / partials-floating-promo not converted yet: render empty locally until merge
        assert!(out.contains("sp-topbar") && out.contains("/matches/football") && out.contains("\"currentPage\":\"football\"")
            && out.contains("/tournaments"), "{out}");
        for p in ["admin/audit-logs", "admin/fraud-monitoring", "admin/password-resets", "admin/security-overview",
                  "admin/sms-deposit", "admin/system-diagnostics", "admin/telegram", "admin/withdrawals",
                  "login", "match-detail", "payment/admin-payment-methods", "profile/referral",
                  "profile/support", "sports/index"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }

    #[test]
    fn parity_night7() {
        let out = r("admin-agents", json!({"lang":"en","view":"agents","q":"x","range":{"from":"2026-01-01","to":"2026-01-31","today":"2026-01-31"},
            "overview":{"rows":[{"id":3,"username":"ag<x>","balance":1234.5,"isBlocked":false}],"totals":{},"split":null},
            "foundUsers":[{"id":7,"username":"u<x>","agent_id":3,"agent_username":"ag","is_banned":false,"coins":50,"last_login":"2026-01-02T00:00:00.000Z"}],
            "history":[]}));
        assert!(out.contains("ag&lt;x&gt;") && out.contains("1,234.50") && out.contains("/admin/agents/3/credit")
            && out.contains("agent_list_heading") && out.contains("u&lt;x&gt;"), "{out}");
        let out = r("admin-agents", json!({"lang":"en","view":"summary","q":"","range":{"from":"2026-01-01","to":"2026-01-31","today":"2026-01-31"},
            "overview":{"rows":[],"totals":{"agents":2,"usersCount":9},"split":{"normalUsers":{"staked":100,"paidout":40,"profit":60},
            "agentUsers":{"staked":50,"paidout":80,"profit":-30},"all":{"staked":150,"paidout":120,"profit":30}}},
            "foundUsers":[],"history":[]}));
        assert!(out.contains("+60.00") && out.contains("−30.00") && out.contains("agent_pl_split_heading"), "{out}");
        let out = r("admin-api-logs", json!({"logs":[{"id":1,"created_at":"2026-01-02T03:04:05.000Z","method":"GET","endpoint":"/x<y>",
            "status_code":200,"response_time_ms":12,"ip":"1.2.3.4","username":"u<x>","api_key_name":"k"}],
            "total":1,"analytics":{"total_requests":10,"success_count":8,"error_count":2,"avg_response_ms":12.6,"max_response_ms":99},
            "filters":{"endpoint":"a","api_key_id":"2"},"apiKeys":[{"id":2,"name":"key<x>"}],
            "topKeys":[{"name":"k<x>","request_count":5}],"page":1,"totalPages":2}));
        assert!(out.contains("/x&lt;y&gt;") && out.contains("ui-badge--success") && out.contains("Jan 2, 2026")
            && out.contains("export.csv?endpoint=a") && out.contains("key&lt;x&gt;") && out.contains("selected"), "{out}");
        let out = r("admin-chat", json!({"user":{"id":9}}));
        assert!(out.contains("adminChatConfig") && out.contains("ach_title") && out.contains("/js/admin-chat.js"), "{out}");
        let out = r("admin-feature-flags", json!({"created":true,
            "flags":[{"id":1,"key":"deposit","enabled":true},{"id":2,"key":"custom_x","enabled":false}],
            "groups":[{"category":"wallet","label":"Wallet","flags":[
                {"id":1,"key":"deposit","label":"Dep<x>","description":"d","icon":"fa-wallet","enabled":true,"managed":true,
                 "updated_at":"2026-01-02T03:04:05.000Z","updated_by_username":"boss"},
                {"id":2,"key":"custom_x","label":"Custom","enabled":false,"managed":false}]}]}));
        assert!(out.contains("ff-on") && out.contains("Dep&lt;x&gt;") && out.contains("data-confirm")
            && out.contains("ff-del") && out.contains("1/2"), "{out}");
        let out = r("admin-leaderboard", json!({"entries":[{"rank":1,"username":"u<x>","id":5,"email":"e@x","total_points":12345,
            "coins":100,"wins":2,"total_bets":3,"is_banned":false}],"total":1,"page":1,"totalPages":1,"search":"","status":"",
            "contest":{"monthName":"Jan","leaders":[{"rank":1,"username":"r<x>","referrals":4,"prize":"100"}]}}));
        assert!(out.contains("@u&lt;x&gt;") && out.contains("12,345") && out.contains("lb-rank-1")
            && out.contains("/admin/leaderboard/5/toggle-ban") && out.contains("@r&lt;x&gt;"), "{out}");
        let out = r("admin-logs", json!({"lang":"en",
            "logs":[{"created_at":"2026-01-02T03:04:05.000Z","category":"auth<x>","severity":"critical","actor_type":"admin",
                     "actor_username":"boss","actor_id":1,"action":"login","resource_type":"user","resource_id":7,
                     "ip_address":"1.1.1.1","metadata":{"a":"<x>"}}],
            "categories":["auth"],"severities":["critical"],"filters":{"category":"auth"},
            "categoryCounts":[{"category":"auth","count":3}],"severityCounts":[{"severity":"critical","count":2}],
            "total":1,"page":1,"totalPages":2}));
        assert!(out.contains("auth&lt;x&gt;") && out.contains("ui-badge--danger")
            && out.contains("{&#34;a&#34;:&#34;&lt;x&gt;&#34;}") && out.contains("/admin/logs?category=auth"), "{out}");
        let out = r("admin-vip", json!({"lang":"en",
            "levels":[{"level":1,"name":"Gold<x>","icon":"👑","is_active":true,"min_turnover":100,"upgrade_bonus":50}],
            "analytics":{"perLevel":[{"icon":"👑","name":"Gold","level":1,"userCount":3,"totalTurnover":1000.4,
                "totalUpgradeBonus":10,"totalDailyBonus":1,"totalWeeklyBonus":2,"totalMonthlyBonus":3,"totalCashback":4}],
                "upgradeStats":[{"upgradeCount":2}],"grandTotalBonus":500.6}}));
        assert!(out.contains("Gold&lt;x&gt;") && out.contains(">501<") && out.contains("/admin/vip/save"), "{out}");
        let out = r("help-center", json!({"communityLinks":{"telegram":"https://t.me/x?a=<b>","facebook":"https://fb.example/g"}}));
        assert!(out.contains("help_center_title") && out.contains("https://t.me/x?a=&lt;b&gt;")
            && out.contains("community_facebook"), "{out}");
        let out = r("news", json!({"lang":"en","sport":"football",
            "news":[{"id":4,"title":"T<x>","author":"A","views":10,"created_at":"2026-01-02T00:00:00.000Z","image":"/i.png"}]}));
        assert!(out.contains("T&lt;x&gt;") && out.contains("btn-primary") && out.contains("1/2/2026")
            && out.contains("/news/4"), "{out}");
        let out = r("payment-withdraw", json!({"cards":[{"id":1,"bank_name":"bKash<x>","account_number":"017"}],
            "cryptoCards":[],"coins":123.456,"hasWithdrawPin":true,"minWithdraw":100,"feePct":1.5,"siteName":"Bet420",
            "withdrawalWindow":{"open":true},
            "withdrawLock":{"allowed":false,"pending":[{"required":1000,"completed":250,"remaining":750}]}}));
        assert!(out.contains("bKash&lt;x&gt;") && out.contains("/images/bkash.png") && out.contains("123.46")
            && out.contains("to-modal show") && out.contains("750.00") && out.contains("disabled")
            && out.contains("wd_complete_turnover"), "{out}");
        let out = r("predictions", json!({"predictions":[{"league":"L<x>","date":"2026-01-02","time":"20:00",
            "home_team":"H","away_team":"A","prediction":"H win","probability":60,"odds_home":1.5,"odds_away":2.5}]}));
        assert!(out.contains("L&lt;x&gt;") && out.contains("60%") && out.contains("H win"), "{out}");
        let out = r("profile-cashback", json!({"lang":"en","cashback":{"yesterday":"2026-01-01",
            "byCategory":{"sports":{"amount":10.5,"available":true,"claimed":false,"label":"Sports<x>","netLoss":210},
                          "casino":{"amount":0,"available":false,"claimed":true,"label":"Casino","netLoss":0},
                          "live":{"amount":5,"available":false,"claimed":false,"label":"Live","netLoss":100}},
            "weekly":{"cashbackEarned":100},"monthly":{"cashbackEarned":400}}}));
        assert!(out.contains("Sports&lt;x&gt;") && out.contains("15.50") && out.contains("value=\"sports\"")
            && out.contains("cb_claimed"), "{out}");
        let out = r("profile-freebet", json!({"lang":"en","freebets":[
            {"id":1,"amount":100,"status":"active","created_at":"2026-01-02T00:00:00.000Z"},
            {"id":2,"amount":50,"status":"used","created_at":"2026-01-02T00:00:00.000Z"}]}));
        assert!(out.contains("/profile/freebet/claim/1") && out.contains("fb_used"), "{out}");
        let out = r("profile-index", json!({"lang":"en","baseUrl":"https://x.example","siteName":"Bet420",
            "user":{"id":7,"username":"u<x>","avatar":"","vip_level":2,"total_points":1234,"coins":123456,
                    "created_at":"2026-01-02T00:00:00.000Z"},
            "communityLinks":{"telegram":"https://t.me/x"}}));
        assert!(out.contains("u&lt;x&gt;") && out.contains("VIP2") && out.contains("ID: 100007")
            && out.contains("123,456") && out.contains("width: 23.4%") && out.contains("\"uid\":100007"), "{out}");
        let out = r("profile-responsible", json!({"lang":"en",
            "rg":{"daily_deposit_limit":5000,"self_exclude_until":"2999-01-01T00:00:00.000Z"}}));
        // locale file নেই test-এ: t() key ফেরত দেয়, {value} বসে না
        assert!(out.contains("rg_current_limit") && out.contains("rg_excluded_until"), "{out}");
        for p in ["admin/agents", "admin/api-logs", "admin/chat", "admin/feature-flags", "admin/leaderboard",
                  "admin/logs", "admin/vip", "help-center", "news", "payment/withdraw", "predictions",
                  "profile/cashback", "profile/freebet", "profile/index", "profile/responsible",
                  "partials/footer", "partials/floating-promo"] {
            assert!(name_for_path(&format!("/app/views/{p}.ejs")).is_some(), "{p}");
        }
    }
}
