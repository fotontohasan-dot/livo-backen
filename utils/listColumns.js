// utils/listColumns.js
// অ্যাডমিন/প্রোফাইল পেজে যে কলামগুলো যায় তার নির্দিষ্ট তালিকা — গোপন কলাম (হ্যাশ, টোকেন, গেটওয়ের কাঁচা উত্তর) কখনো নয়।
const PAYMENT_ROW_COLS = `pr.id, pr.user_id, pr.type, pr.method, pr.amount, pr.transaction_id, pr.account_number,
  pr.status, pr.created_at, pr.fee_amount`;
const PAYMENT_LIST_COLS = `${PAYMENT_ROW_COLS}, u.username, u.avatar`;

const USER_DETAIL_COLS = `id, username, email, phone, full_name, avatar, role, role_key, coins, total_deposited, total_turnover, total_points,
  vip_level, referral_code, is_banned, admin_note, kyc_status, last_login, last_ip, login_count, created_at, email_verified, totp_enabled,
  self_exclude_until, deleted_at, agent_id`;

const PROFILE_COLS = `id, username, email, phone, full_name, avatar, role, coins, demo_balance, total_points, loyalty_points, vip_level,
  referral_code, email_verified, kyc_status, created_at, preferred_language, agent_id`;

const API_KEY_COLS = 'k.id, k.name, k.description, k.scopes, k.enabled, k.expires_at, k.last_used, k.created_by, k.created_at';

const LOGIN_LOG_COLS = `l.id, l.user_id, l.ip, l.user_agent, l.created_at, l.is_new_device, l.location,
  l.is_vpn, l.is_proxy, l.is_tor, l.is_hosting, l.ip_risk_score`;

const DEVICE_SESSION_COLS = `id, device_name, browser, os, device_type, ip, location, is_new_device, is_trusted, trusted_at, device_label,
  created_at, last_activity`;

const BAD_DEBT_COLS = ['id', 'user_id', 'login_name', 'transfer_no', 'transfer_type', 'round_no', 'payout_amount', 'deducted', 'bad_amount',
  'bad_amount_bdt', 'status', 'note', 'created_at', 'resolved_at'];

module.exports = {
  PAYMENT_ROW_COLS, PAYMENT_LIST_COLS, USER_DETAIL_COLS, PROFILE_COLS, API_KEY_COLS, LOGIN_LOG_COLS, DEVICE_SESSION_COLS, BAD_DEBT_COLS
};
