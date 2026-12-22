const SESSION_USER_FIELDS = ['id','username','email','phone','full_name','avatar','role','role_key','coins','demo_balance','vip_level','total_points','referral_code','email_verified','kyc_status','created_at','preferred_language','agent_id','verification_pending','is_banned'];
function sessionUser(u) {
  if (!u) return null;
  const safe = {};
  for (const k of SESSION_USER_FIELDS) if (u[k] !== undefined) safe[k] = u[k];
  return safe;
}
module.exports = { sessionUser, SESSION_USER_FIELDS };
