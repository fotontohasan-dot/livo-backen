// utils/adminNav.js
// ---------------------------------------------------------------------------
// অ্যাডমিন নেভিগেশনের কাঠামো — একটাই সত্যের উৎস।
//
// নিয়ম (রিডিজাইন ব্রিফ): একটা কাজ একটা জায়গায়, আর অ্যাডমিন যে কাজ সবচেয়ে
// বেশি করেন সেটা মেনুর সবার উপরে। ১০টা গ্রুপ, ৩৪টা মেনু লিংক। একই কাজের
// পেজগুলো একটা মেনু লিংকের নিচে `tabs` হয়ে বসেছে — পেজের ভেতরে উপরের দিকে
// ট্যাব (views/admin/partials/ui/tabs.ejs)।
//
// প্রতিটা ট্যাবের নিজের URL — পুরোনো পেজের URL-ই ট্যাবের URL। তাই পুরোনো
// বুকমার্ক/লিংক ঠিক ট্যাবে খোলে, কোনো redirect লাগে না। যে পেজ সত্যিই
// সরানো বা একত্র হয়েছে তার পুরোনো URL থেকে 301 redirect — নিচের REDIRECTS।
//
// permission: services/rbac.js-এর PERMISSIONS ক্যাটালগের key, এবং রুটের
// requirePermission()-এর সাথে হুবহু এক (tests/render/adminNavIntegrity.test.js
// মিলিয়ে দেখে)। মেনু বা ট্যাব লুকানো শুধু দেখার সুবিধা — আসল সুরক্ষা রুটেই।
//   • কোনো ট্যাবের permission না থাকলে সেই ট্যাব দেখায় না।
//   • একটা পেজের সব ট্যাব লুকানো থাকলে মেনুর লিংকটাও দেখায় না।
//   • মেনু লিংকের href = প্রথম দেখা যায় এমন ট্যাব।
//
// match: ট্যাবের সাথে আর কোন পাথ "এই পেজেরই অংশ" (যেমন /admin/users/123 →
// সব ইউজার)। query: ট্যাব যদি একই পাথে query দিয়ে আলাদা হয় (পেমেন্ট:
// ?tab=deposit / ?tab=withdraw); default: query না থাকলে কোন ট্যাব।
// ---------------------------------------------------------------------------

const NAV = [
  {
    id: 'dashboard', label: 'Dashboard', labelKey: 'anav_g_dashboard', icon: 'fa-gauge-high',
    items: [
      { id: 'dashboard', href: '/admin', label: 'Dashboard', labelKey: 'anav_dashboard', icon: 'fa-gauge-high',
        active: 'dashboard', permission: 'dashboard_view', match: ['/admin/dashboard'] }
    ]
  },
  {
    id: 'payments', label: 'Payments', labelKey: 'anav_g_payments', icon: 'fa-wallet',
    items: [
      { id: 'payment-approval', label: 'Pending approval', labelKey: 'anav_payment_approval', descKey: 'anav_payment_approval_desc',
        icon: 'fa-money-bill-transfer', badge: 'payments',
        tabs: [
          { href: '/payment/admin/payments?tab=deposit', label: 'Deposits', labelKey: 'anav_tab_deposits', icon: 'fa-arrow-down',
            active: 'payments', permission: 'payments_view', query: { tab: 'deposit' }, default: true, badge: 'deposits' },
          { href: '/payment/admin/payments?tab=withdraw', label: 'Withdrawals', labelKey: 'anav_tab_withdrawals', icon: 'fa-arrow-up',
            active: 'payments-withdraw', permission: 'payments_view', query: { tab: 'withdraw' }, badge: 'withdrawals' }
        ] },
      { id: 'transactions', href: '/admin/transactions', label: 'Transactions', labelKey: 'anav_transactions', icon: 'fa-receipt',
        active: 'transactions', permission: 'reports_view' },
      { id: 'payment-methods', label: 'Payment methods', labelKey: 'anav_payment_methods', descKey: 'anav_payment_methods_desc', icon: 'fa-building-columns',
        tabs: [
          { href: '/payment/admin/payment-methods', label: 'Methods', labelKey: 'anav_tab_methods', icon: 'fa-money-check-dollar',
            active: 'payment-methods', permission: 'payment_methods_manage' },
          { href: '/payment/admin/sms-deposit', label: 'SMS deposit', labelKey: 'anav_tab_sms_deposit', icon: 'fa-comment-sms',
            active: 'sms-deposit', permission: 'sms_deposit_manage' },
          { href: '/payment/admin/withdrawal-window', label: 'Withdrawal schedule', labelKey: 'anav_tab_withdrawal_window', icon: 'fa-clock',
            active: 'withdrawal-window', permission: 'withdrawal_window_manage' }
        ] },
      { id: 'finance-reports', label: 'Financial reports', labelKey: 'anav_finance_reports', descKey: 'anav_finance_reports_desc', icon: 'fa-chart-pie',
        tabs: [
          { href: '/payment/admin/summary', label: 'Daily summary', labelKey: 'anav_tab_daily_summary', icon: 'fa-calendar-day',
            active: 'summary', permission: 'reports_view' },
          { href: '/payment/admin/deposits', label: 'Deposit report', labelKey: 'anav_tab_deposit_report', icon: 'fa-chart-column',
            active: 'deposits', permission: 'payments_view' }
        ] }
    ]
  },
  {
    id: 'users', label: 'Users', labelKey: 'anav_g_users', icon: 'fa-users',
    items: [
      { id: 'users', href: '/admin/users', label: 'All users', labelKey: 'anav_users', icon: 'fa-users',
        active: 'users', permission: 'users_view', match: ['/admin/users/'] },
      { id: 'kyc', href: '/admin/kyc', label: 'KYC', labelKey: 'anav_kyc', icon: 'fa-id-card',
        active: 'kyc', permission: 'kyc_view', badge: 'kyc' },
      { id: 'password-resets', href: '/admin/password-resets', label: 'Password resets', labelKey: 'anav_password_resets', icon: 'fa-key',
        active: 'password-resets', permission: 'users_view' },
      { id: 'agents', href: '/admin/agents', label: 'Agents', labelKey: 'anav_agents', icon: 'fa-user-tie',
        active: 'agents', permission: 'agents_manage', match: ['/admin/agents/'] }
    ]
  },
  {
    id: 'games', label: 'Games & betting', labelKey: 'anav_g_games', icon: 'fa-dice',
    items: [
      { id: 'bets', label: 'Bets', labelKey: 'anav_bets', descKey: 'anav_bets_desc', icon: 'fa-ticket',
        tabs: [
          { href: '/admin/bets', label: 'All bets', labelKey: 'anav_tab_all_bets', icon: 'fa-list',
            active: 'bets', permission: 'games_manage' },
          { href: '/admin/stuck-rounds', label: 'Stuck rounds', labelKey: 'anav_tab_stuck_rounds', icon: 'fa-hourglass-half',
            active: 'stuck-rounds', permission: 'system_diagnostics_manage' }
        ] },
      { id: 'casino-games', href: '/admin/games', label: 'Casino games', labelKey: 'anav_casino_games', icon: 'fa-gamepad',
        active: 'games', permission: 'games_manage', exact: true },
      { id: 'providers', label: 'Game providers', labelKey: 'anav_providers', descKey: 'anav_providers_desc', icon: 'fa-plug-circle-bolt',
        tabs: [
          { href: '/admin/games/providers', label: 'Status', labelKey: 'anav_tab_provider_status', icon: 'fa-signal',
            active: 'providers', permission: 'games_manage' },
          { href: '/admin/games/providers/setup', label: 'Setup', labelKey: 'anav_tab_provider_setup', icon: 'fa-sliders',
            active: 'providers-setup', permission: 'settings_edit' }
        ] },
      { id: 'matches', href: '/admin/matches', label: 'Matches & markets', labelKey: 'anav_matches', icon: 'fa-futbol',
        active: 'matches', permission: 'matches_manage', match: ['/admin/markets/'] },
      { id: 'tournaments', href: '/admin/tournaments', label: 'Tournaments', labelKey: 'anav_tournaments', icon: 'fa-trophy',
        active: 'tournaments', permission: 'matches_manage' }
    ]
  },
  {
    id: 'rewards', label: 'Promotions & rewards', labelKey: 'anav_g_rewards', icon: 'fa-gift',
    items: [
      { id: 'bonuses', href: '/admin/bonuses', label: 'Bonuses', labelKey: 'anav_bonuses', icon: 'fa-gift',
        active: 'bonuses', permission: 'bonus_manage' },
      { id: 'promotions', href: '/admin/promotions', label: 'Promotions', labelKey: 'anav_promotions', icon: 'fa-bullhorn',
        active: 'promotions', permission: 'content_manage' },
      { id: 'vip', label: 'VIP', labelKey: 'anav_vip', descKey: 'anav_vip_desc', icon: 'fa-crown',
        tabs: [
          { href: '/admin/vip', label: 'Levels', labelKey: 'anav_tab_vip_levels', icon: 'fa-layer-group',
            active: 'vip', permission: 'vip_manage', exact: true },
          { href: '/admin/vip/history', label: 'History', labelKey: 'anav_tab_vip_history', icon: 'fa-clock-rotate-left',
            active: 'vip-history', permission: 'vip_manage' }
        ] },
      { id: 'referrals', href: '/admin/referrals', label: 'Referrals', labelKey: 'anav_referrals', icon: 'fa-user-group',
        active: 'referrals', permission: 'reports_view' },
      { id: 'leaderboard', label: 'Leaderboard & contests', labelKey: 'anav_leaderboard', descKey: 'anav_leaderboard_desc', icon: 'fa-ranking-star',
        tabs: [
          { href: '/admin/leaderboard', label: 'Leaderboard', labelKey: 'anav_tab_leaderboard', icon: 'fa-ranking-star',
            active: 'leaderboard', permission: 'reports_view', exact: true },
          { href: '/admin/leaderboard/contest/payouts', label: 'Payouts', labelKey: 'anav_tab_contest_payouts', icon: 'fa-sack-dollar',
            active: 'contest-payouts', permission: 'reports_view' },
          { href: '/admin/leaderboard/contest/history', label: 'History', labelKey: 'anav_tab_contest_history', icon: 'fa-clock-rotate-left',
            active: 'contest-history', permission: 'reports_view' }
        ] }
    ]
  },
  {
    id: 'support', label: 'Support', labelKey: 'anav_g_support', icon: 'fa-headset',
    items: [
      { id: 'live-chat', href: '/chat/admin', label: 'Live chat', labelKey: 'anav_live_chat', icon: 'fa-comments',
        active: 'chat', permission: 'support_view', badge: 'chats' },
      { id: 'tickets', label: 'Tickets', labelKey: 'anav_tickets', descKey: 'anav_tickets_desc', icon: 'fa-life-ring', badge: 'support',
        tabs: [
          { href: '/admin/support', label: 'Support', labelKey: 'anav_tab_support', icon: 'fa-life-ring',
            active: 'support', permission: 'support_view' },
          { href: '/admin/tickets', label: 'Tickets', labelKey: 'anav_tab_tickets', icon: 'fa-ticket-simple',
            active: 'tickets', permission: 'games_manage' }
        ] }
    ]
  },
  {
    id: 'content', label: 'Notifications & content', labelKey: 'anav_g_content', icon: 'fa-bell',
    items: [
      { id: 'notifications', label: 'Send notification', labelKey: 'anav_notifications', descKey: 'anav_notifications_desc', icon: 'fa-paper-plane',
        tabs: [
          { href: '/admin/notifications', label: 'Send', labelKey: 'anav_tab_send', icon: 'fa-paper-plane',
            active: 'notifications', permission: 'settings_edit' },
          { href: '/admin/notification-templates', label: 'Templates', labelKey: 'anav_tab_templates', icon: 'fa-envelope-open-text',
            active: 'notification-templates', permission: 'settings_edit', match: ['/admin/notification-templates/'] }
        ] },
      { id: 'telegram', href: '/admin/telegram', label: 'Telegram alerts', labelKey: 'anav_telegram', icon: 'fa-paper-plane',
        active: 'telegram', permission: 'settings_view' },
      { id: 'announcements', label: 'Announcements, popups, news', labelKey: 'anav_announcements', descKey: 'anav_announcements_desc', icon: 'fa-bullhorn',
        tabs: [
          { href: '/admin/announcements', label: 'Announcements', labelKey: 'anav_tab_announcements', icon: 'fa-bell',
            active: 'announcements', permission: 'content_manage' },
          { href: '/admin/popups', label: 'Popups', labelKey: 'anav_tab_popups', icon: 'fa-window-restore',
            active: 'popups', permission: 'settings_edit' },
          { href: '/admin/news', label: 'News', labelKey: 'anav_tab_news', icon: 'fa-newspaper',
            active: 'news', permission: 'content_manage' }
        ] }
    ]
  },
  {
    id: 'security', label: 'Risk & security', labelKey: 'anav_g_security', icon: 'fa-shield-halved',
    items: [
      { id: 'security-overview', href: '/admin/security-overview', label: 'Security overview', labelKey: 'anav_security_overview', icon: 'fa-shield-halved',
        active: 'security-overview', permission: 'activity_log_view' },
      { id: 'fraud', label: 'Fraud', labelKey: 'anav_fraud', descKey: 'anav_fraud_desc', icon: 'fa-triangle-exclamation',
        tabs: [
          { href: '/admin/fraud-monitoring', label: 'Monitoring', labelKey: 'anav_tab_monitoring', icon: 'fa-binoculars',
            active: 'fraud-monitoring', permission: 'bot_monitoring_manage' },
          { href: '/admin/fraud-logs', label: 'Logs', labelKey: 'anav_tab_logs', icon: 'fa-file-shield',
            active: 'fraud-logs', permission: 'bot_monitoring_manage' },
          { href: '/admin/duplicate-accounts', label: 'Duplicate accounts', labelKey: 'anav_tab_duplicates', icon: 'fa-clone',
            active: 'duplicate-accounts', permission: 'bot_monitoring_manage' }
        ] },
      { id: 'bots', label: 'Bots & IP', labelKey: 'anav_bots', descKey: 'anav_bots_desc', icon: 'fa-robot',
        tabs: [
          { href: '/admin/bot-monitoring', label: 'Monitoring', labelKey: 'anav_tab_monitoring', icon: 'fa-robot',
            active: 'bot-monitoring', permission: 'bot_monitoring_manage', exact: true },
          { href: '/admin/bot-logs', label: 'Logs', labelKey: 'anav_tab_logs', icon: 'fa-list-ul',
            active: 'bot-logs', permission: 'bot_monitoring_manage' },
          { href: '/admin/bot-monitoring/ip-rules', label: 'IP rules', labelKey: 'anav_tab_ip_rules', icon: 'fa-network-wired',
            active: 'ip-rules', permission: 'bot_monitoring_manage' }
        ] },
      { id: 'logs', label: 'Logs & audit', labelKey: 'anav_logs', descKey: 'anav_logs_desc', icon: 'fa-file-contract',
        tabs: [
          { href: '/admin/audit-logs', label: 'Audit', labelKey: 'anav_tab_audit', icon: 'fa-file-contract',
            active: 'audit-logs', permission: 'activity_log_view' },
          { href: '/admin/activity', label: 'Activity', labelKey: 'anav_tab_activity', icon: 'fa-list-check',
            active: 'logs', permission: 'activity_log_view' },
          { href: '/admin/login-history', label: 'Login history', labelKey: 'anav_tab_login_history', icon: 'fa-clock-rotate-left',
            active: 'login-history', permission: 'activity_log_view' },
          { href: '/admin/api-logs', label: 'API logs', labelKey: 'anav_tab_api_logs', icon: 'fa-code-compare',
            active: 'api-logs', permission: 'reports_view' }
        ] }
    ]
  },
  {
    id: 'reports', label: 'Reports', labelKey: 'anav_g_reports', icon: 'fa-chart-column',
    items: [
      { id: 'reports', href: '/admin/reports', label: 'Reports', labelKey: 'anav_reports', icon: 'fa-file-export',
        active: 'reports', permission: 'reports_view' }
    ]
  },
  {
    id: 'system', label: 'System', labelKey: 'anav_g_system', icon: 'fa-gears',
    items: [
      { id: 'settings', label: 'Settings', labelKey: 'anav_settings', descKey: 'anav_settings_desc', icon: 'fa-sliders',
        tabs: [
          { href: '/admin/settings', label: 'Site', labelKey: 'anav_tab_site', icon: 'fa-globe',
            active: 'settings', permission: 'settings_view' },
          { href: '/admin/system-settings', label: 'System', labelKey: 'anav_tab_system', icon: 'fa-server',
            active: 'system-settings', permission: 'settings_view' },
          { href: '/admin/features', label: 'Features', labelKey: 'anav_tab_features', icon: 'fa-toggle-on',
            active: 'features', permission: 'settings_edit', match: ['/admin/feature-flags'] },
          { href: '/admin/localization', label: 'Language', labelKey: 'anav_tab_language', icon: 'fa-language',
            active: 'localization', permission: 'settings_edit' }
        ] },
      { id: 'health', label: 'System health', labelKey: 'anav_health', descKey: 'anav_health_desc', icon: 'fa-heart-pulse',
        tabs: [
          { href: '/admin/system-diagnostics', label: 'Overview', labelKey: 'anav_tab_overview', icon: 'fa-heart-pulse',
            active: 'system-diagnostics', permission: 'system_diagnostics_view' },
          { href: '/admin/security-status', label: 'Security status', labelKey: 'anav_tab_security_status', icon: 'fa-shield-halved',
            active: 'security-status', permission: 'system_diagnostics_view' },
          { href: '/admin/diagnostics', label: 'Diagnostics', labelKey: 'anav_tab_diagnostics', icon: 'fa-stethoscope',
            active: 'diagnostics', permission: 'system_diagnostics_view' },
          { href: '/admin/integrations', label: 'Integrations', labelKey: 'anav_tab_integrations', icon: 'fa-plug',
            active: 'integrations', permission: 'system_diagnostics_view' },
          { href: '/admin/sentry-status', label: 'Sentry', labelKey: 'anav_tab_sentry', icon: 'fa-bug',
            active: 'sentry-status', permission: 'system_diagnostics_view' }
        ] },
      { id: 'queues', label: 'Queues & cron', labelKey: 'anav_queues', descKey: 'anav_queues_desc', icon: 'fa-layer-group',
        tabs: [
          { href: '/admin/queues', label: 'Queues', labelKey: 'anav_tab_queues', icon: 'fa-layer-group',
            active: 'queues', permission: 'cron_jobs_manage' },
          { href: '/admin/cron-jobs', label: 'Cron jobs', labelKey: 'anav_tab_cron', icon: 'fa-clock',
            active: 'cron-jobs', permission: 'cron_jobs_manage', match: ['/admin/cron-jobs/'] }
        ] },
      { id: 'backups', label: 'Cache & backups', labelKey: 'anav_backups', descKey: 'anav_backups_desc', icon: 'fa-database',
        tabs: [
          { href: '/admin/backups', label: 'Backups', labelKey: 'anav_tab_backups', icon: 'fa-database',
            active: 'backups', permission: 'backups_manage' },
          { href: '/admin/cache', label: 'Cache', labelKey: 'anav_tab_cache', icon: 'fa-bolt',
            active: 'cache', permission: 'system_diagnostics_view' }
        ] },
      { id: 'api-keys', href: '/admin/api-keys', label: 'API keys', labelKey: 'anav_api_keys', icon: 'fa-key',
        active: 'api-keys', permission: 'settings_view' },
      { id: 'roles', label: 'Admins & roles', labelKey: 'anav_roles', descKey: 'anav_roles_desc', icon: 'fa-user-shield',
        tabs: [
          { href: '/admin/roles', label: 'Roles', labelKey: 'anav_tab_roles', icon: 'fa-user-shield',
            active: 'roles', permission: 'roles_manage', exact: true, match: ['/admin/roles/'] },
          { href: '/admin/roles/matrix', label: 'Permission matrix', labelKey: 'anav_tab_matrix', icon: 'fa-table-cells',
            active: 'roles-matrix', permission: 'roles_manage' },
          { href: '/admin/user-roles', label: 'User roles', labelKey: 'anav_tab_user_roles', icon: 'fa-user-tag',
            active: 'user-roles', permission: 'roles_manage' }
        ] }
    ]
  }
];

// সরানো/একত্র করা পেজ → নতুন জায়গা (301)। routes/adminRedirects.js মাউন্ট করে।
const REDIRECTS = {
  '/admin/deposits': '/payment/admin/payments?tab=deposit',
  '/admin/withdrawals': '/payment/admin/payments?tab=withdraw',
  '/admin/feature-flags': '/admin/features',
  '/admin/dashboard': '/admin'
};

// কমান্ড প্যালেটের দ্রুত কাজ। permission না থাকলে দেখায় না।
// type 'post' — নিশ্চিতকরণের পর CSRF টোকেনসহ ফর্ম POST; 'link' — শুধু যাওয়া।
const QUICK_ACTIONS = [
  { id: 'send-notification', type: 'link', href: '/admin/notifications', labelKey: 'anav_qa_send_notification', icon: 'fa-paper-plane', permission: 'settings_edit' },
  { id: 'sync-games', type: 'post', href: '/admin/games/sync', labelKey: 'anav_qa_sync_games', icon: 'fa-rotate', permission: 'games_manage', confirmKey: 'anav_qa_sync_games_confirm' },
  { id: 'clear-cache', type: 'post', href: '/admin/cache/clear', labelKey: 'anav_qa_clear_cache', icon: 'fa-broom', permission: 'cron_jobs_manage', confirmKey: 'anav_qa_clear_cache_confirm', danger: true },
  { id: 'pending-deposits', type: 'link', href: '/payment/admin/payments?tab=deposit', labelKey: 'anav_qa_pending_deposits', icon: 'fa-arrow-down', permission: 'payments_view' },
  { id: 'pending-withdrawals', type: 'link', href: '/payment/admin/payments?tab=withdraw', labelKey: 'anav_qa_pending_withdrawals', icon: 'fa-arrow-up', permission: 'payments_view' },
  { id: 'pending-kyc', type: 'link', href: '/admin/kyc', labelKey: 'anav_qa_pending_kyc', icon: 'fa-id-card', permission: 'kyc_view' }
];

// ---------------------------------------------------------------------------

function tabsOf(item) {
  return item.tabs && item.tabs.length ? item.tabs : null;
}

/** আইটেমের প্রথম ট্যাব (বা নিজে) — ট্যাবহীন আইটেম একটা এক-ট্যাবের পেজ। */
function entriesOf(item) {
  return tabsOf(item) || [item];
}

/** সব গ্রুপ মিলিয়ে সমতল মেনু আইটেম তালিকা। */
function allItems() {
  return NAV.reduce((acc, g) => acc.concat(g.items), []);
}

/** প্রতিটা আইটেমের href — ট্যাবওয়ালা আইটেমে প্রথম ট্যাবের href। */
function hrefOf(item) {
  return item.href || (tabsOf(item) ? item.tabs[0].href : null);
}

/** মেনুর লিংকগুলো (প্রতিটা আইটেমের একটা)। */
function allHrefs() {
  return allItems().map(hrefOf);
}

/** মেনু ও ট্যাব মিলিয়ে প্রতিটা গন্তব্য — "কোনো পেজ হারায়নি" যাচাইয়ের জন্য। */
function allDestinations() {
  const out = [];
  for (const item of allItems()) {
    for (const e of entriesOf(item)) {
      out.push(e.href);
      // ট্যাবের ?tab=… ছাড়া মূল পাথটাও এই পেজেরই গন্তব্য
      const base = e.href.split('?')[0];
      if (base !== e.href) out.push(base);
      (e.match || []).forEach((m) => { if (!m.endsWith('/')) out.push(m); });
    }
  }
  return Array.from(new Set(out));
}

function allowed(entry, isSuperAdmin, perms) {
  return isSuperAdmin || !entry.permission || (perms && perms[entry.permission] === true);
}

/**
 * অ্যাডমিনের permission অনুযায়ী ফিল্টার করা নেভিগেশন।
 * ট্যাব permission অনুযায়ী বাদ যায়; সব ট্যাব বাদ গেলে আইটেম বাদ; খালি গ্রুপ বাদ।
 * ফেরত দেওয়া আইটেমের href = প্রথম অনুমোদিত ট্যাব।
 */
function navFor(isSuperAdmin, permissions) {
  const perms = permissions || {};
  return NAV.map((g) => {
    const items = g.items.map((item) => {
      if (!tabsOf(item)) return allowed(item, isSuperAdmin, perms) ? item : null;
      const tabs = item.tabs.filter((tb) => allowed(tb, isSuperAdmin, perms));
      if (!tabs.length) return null;
      return Object.assign({}, item, { tabs, href: tabs[0].href });
    }).filter(Boolean);
    return Object.assign({}, g, { items });
  }).filter((g) => g.items.length > 0);
}

function queryMatches(entry, query) {
  if (!entry.query) return true;
  const q = query || {};
  return Object.keys(entry.query).every((k) => {
    if (q[k] === undefined || q[k] === '') return !!entry.default;
    return String(q[k]) === String(entry.query[k]);
  });
}

function pathMatches(entry, path) {
  const base = entry.href.split('?')[0];
  if (path === base) return true;
  return (entry.match || []).some((m) => (m.endsWith('/') ? path.indexOf(m) === 0 && path.length > m.length : path === m));
}

/**
 * বর্তমান অনুরোধ কোন গ্রুপ/আইটেম/ট্যাবের — URL দিয়ে, না মিললে পেজের active key দিয়ে।
 * nav: navFor()-এর ফল (অনুমোদিত অংশ)। ফেরত: { group, item, tab } বা null।
 */
function resolve(nav, path, query, activeKey) {
  const groups = nav || NAV;
  let found = null;
  for (const g of groups) {
    for (const item of g.items) {
      for (const e of entriesOf(item)) {
        if (pathMatches(e, path) && queryMatches(e, query)) { found = { group: g, item, tab: tabsOf(item) ? e : null }; break; }
      }
      if (found) break;
    }
    if (found) break;
  }
  if (!found && activeKey) {
    for (const g of groups) {
      for (const item of g.items) {
        const e = entriesOf(item).find((x) => x.active === activeKey);
        if (e) { found = { group: g, item, tab: tabsOf(item) ? e : null }; break; }
      }
      if (found) break;
    }
  }
  return found;
}

/** কোন গ্রুপে একটা active key আছে — ওই গ্রুপটা ডিফল্টে খোলা রাখার জন্য। */
function groupForActive(activeKey) {
  const g = NAV.find((group) => group.items.some((i) => entriesOf(i).some((e) => e.active === activeKey)));
  return g ? g.id : null;
}

/** পেজের ভেতরের ট্যাব (অনুমোদিত), সক্রিয়টা চিহ্নিত — tabs.ejs-এর জন্য। */
function tabsFor(resolved, t) {
  if (!resolved || !resolved.item || !tabsOf(resolved.item)) return [];
  const tr = typeof t === 'function' ? t : (k) => k;
  return resolved.item.tabs.map((tb) => ({
    href: tb.href,
    label: tb.labelKey ? tr(tb.labelKey) : tb.label,
    icon: tb.icon,
    active: resolved.tab === tb,
    badge: tb.badge || null
  }));
}

function quickActionsFor(isSuperAdmin, permissions) {
  return QUICK_ACTIONS.filter((a) => allowed(a, isSuperAdmin, permissions || {}));
}

/**
 * কমান্ড প্যালেটের সূচি — প্রতিটা মেনু পেজ আর ট্যাব, বাংলা ও ইংরেজি দুই নামেই।
 * নামগুলো দুই locale থেকে নেওয়া হয় যাতে যেকোনো ভাষায় লিখে খোঁজা যায়।
 */
function paletteIndex(nav, tBn, tEn, t) {
  const out = [];
  const tr = (fn, key, fb) => (key && typeof fn === 'function' ? fn(key) : fb);
  for (const g of nav) {
    for (const item of g.items) {
      const itemLabel = tr(t, item.labelKey, item.label);
      const groupLabel = tr(t, g.labelKey, g.label);
      const words = [tr(tBn, item.labelKey, item.label), tr(tEn, item.labelKey, item.label), tr(tBn, g.labelKey, g.label), tr(tEn, g.labelKey, g.label)];
      out.push({ kind: 'page', href: hrefOf(item), label: itemLabel, group: groupLabel, icon: item.icon, words: words.join(' ').toLowerCase() });
      if (tabsOf(item)) {
        for (const tb of item.tabs) {
          const tw = [tr(tBn, tb.labelKey, tb.label), tr(tEn, tb.labelKey, tb.label)].concat(words);
          out.push({ kind: 'tab', href: tb.href, label: tr(t, tb.labelKey, tb.label), group: itemLabel, icon: tb.icon || item.icon, words: tw.join(' ').toLowerCase() });
        }
      }
    }
  }
  return out;
}

module.exports = {
  NAV, REDIRECTS, QUICK_ACTIONS,
  allItems, allHrefs, allDestinations, hrefOf, entriesOf,
  navFor, resolve, tabsFor, groupForActive, quickActionsFor, paletteIndex
};
