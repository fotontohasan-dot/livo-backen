// services/securityStatus.js
// /admin/security-status পেজের তথ্য: মালিক ফোন থেকে লাইভ সাইটের নিরাপত্তা-সেটিং মিলিয়ে দেখেন।
// এখানে শুধু হ্যাঁ/না, সংখ্যা, সময় আর ভেরিয়েবলের নাম যায়; কোনো env বা গোপন মান কখনো নয়।
// ব্যতিক্রম একটাই: যিনি পেজ খুলেছেন তাঁর নিজের IP।
const { pool } = require('../db');
const { resolveTrustProxyHops } = require('../utils/trustProxy');
const { validateSessionSecret, validateDatabaseUrl } = require('./envValidator');
const { isProductionEnv } = require('../utils/envMode');
const { maxAgeSeconds } = require('../utils/callbackFreshness');
const appRole = require('./appRole');

const isSet = (name, min = 1) => String(process.env[name] || '').trim().length >= min;

function envRows() {
  return [
    { name: 'DATABASE_URL', required: true, ok: validateDatabaseUrl(process.env.DATABASE_URL).valid },
    { name: 'SESSION_SECRET', required: true, ok: validateSessionSecret(process.env.SESSION_SECRET).valid },
    { name: 'NODE_ENV', required: true, ok: isSet('NODE_ENV') },
    { name: 'PUBLIC_APP_URL', required: true, ok: isSet('PUBLIC_APP_URL') || isSet('BASE_URL') },
    { name: 'TRUST_PROXY_HOPS', required: true, ok: isSet('TRUST_PROXY_HOPS') },
    { name: 'BACKUP_ENCRYPTION_KEY', required: true, ok: isSet('BACKUP_ENCRYPTION_KEY', 32) },
    { name: 'ORIGIN_VERIFY_SECRET', required: true, ok: isSet('ORIGIN_VERIFY_SECRET', 32) },
    { name: 'TURNSTILE_SITE_KEY', required: true, ok: isSet('TURNSTILE_SITE_KEY') },
    { name: 'TURNSTILE_SECRET_KEY', required: true, ok: isSet('TURNSTILE_SECRET_KEY') },
    { name: 'REDIS_URL', required: false, ok: isSet('REDIS_URL') || isSet('REDIS_HOST') },
    { name: 'TELEGRAM_WEBHOOK_SECRET', required: false, ok: isSet('TELEGRAM_WEBHOOK_SECRET') }
  ];
}

const keyRows = () => ['SETTINGS_ENCRYPTION_KEY', 'KYC_ENCRYPTION_KEY', 'BACKUP_ENCRYPTION_KEY', 'TELEGRAM_SETTINGS_KEY']
  .map((name) => ({ name, set: isSet(name, 32) }));

/** লঞ্চের আগে যা বাকি তার নাম (scripts/launchCheck.js ও সিকিউরিটি পাতা)। খালি হলে তবেই "সম্পূর্ণ"। */
function missingForLaunch() {
  const out = [...envRows().filter((e) => e.required && !e.ok), ...keyRows().filter((k) => !k.set && k.name !== 'TELEGRAM_SETTINGS_KEY')].map((x) => x.name);
  if (!isProductionEnv()) out.push('NODE_ENV');
  // APP_DB_PASSWORD থাকলে বুটে অ্যাপ নিজেই সীমিত ইউজার বসায় (services/appRole.js); ব্যর্থ হলে সেটাই বাকি
  if (appRole.currentWarning()) out.push('APP_DB_PASSWORD');
  else if (!require('./logPrivileges').limitedUser() && !appRole.PASSWORD_OK.test(String(process.env.APP_DB_PASSWORD || '').trim())) out.push('MIGRATION_DATABASE_URL');
  return [...new Set(out)];
}

/** রুটগুলোর নিজের দরজা যে ফাংশন দেখে, এখানেও সেগুলোই; তাই পেজ আর রুট আলাদা কথা বলে না। reason: null = চালু */
function callbackRows() {
  const wallet = require('./walletCallback');
  const dbg = require('./dbGaming/config');
  const gates = [
    ...wallet.WALLETS.map((id) => [id, () => wallet.closedReason(id)]),
    ['db-live', () => (require('./liveCasinoService').isConfigured() ? null : 'not_configured')],
    ...['panda-sports', 'db-esports', 'db-slots'].map((id) => [id, () => {
      const c = dbg.readConfig(id);
      return !dbg.isConfigured(c) ? 'not_configured' : c.walletMode !== 'single' ? 'not_single_wallet' : null;
    }]),
    ['plexaris', () => (require('./scorpio/config').isConfigured() ? null : 'not_configured')]
  ];
  return gates.map(([id, gate]) => {
    let reason;
    try { reason = gate(); } catch (_) { reason = 'not_configured'; }
    return { path: `/wallet-callback/${id}`, enabled: reason === null, reason };
  });
}

async function build(req) {
  const withdrawPolicy = require('./withdrawPolicy');
  const settings = require('./settings');
  const [kycRequired, holdHours, commission, blocksProxy, admins, backup, stored, identity] = await Promise.all([
    withdrawPolicy.isKycRequired(),
    withdrawPolicy.getHoldHours(),
    settings.getSetting(require('./paymentFees').ENFORCE_KEY),
    require('./launchPolicy').blocksProxy(),
    pool.query(`SELECT COUNT(*)::int AS total,
                       COUNT(*) FILTER (WHERE role_key IS NULL)::int AS legacy,
                       COUNT(*) FILTER (WHERE totp_enabled IS NOT TRUE OR totp_secret IS NULL)::int AS without_2fa
                  FROM users WHERE (role = 'admin' OR role_key IS NOT NULL) AND deleted_at IS NULL AND is_banned IS NOT TRUE`),
    pool.query(`SELECT created_at, encrypted FROM backup_history WHERE type = 'database' AND status = 'completed' ORDER BY created_at DESC LIMIT 1`),
    require('./keyRotation').status(),
    require('./identityAudit').listConflicts()
  ]);
  const chain = String(req.headers['x-forwarded-for'] || '').split(',').filter((s) => s.trim()).length;
  const last = backup.rows[0];
  const missing = missingForLaunch();
  if (admins.rows[0].without_2fa > 0) missing.push('admin 2FA');
  if (!last || last.encrypted !== true) missing.push('backup');
  return {
    missing,
    production: isProductionEnv(),
    proxy: { ip: req.ip, hops: resolveTrustProxyHops(process.env.TRUST_PROXY_HOPS, () => {}), chain },
    sessionSecretOk: validateSessionSecret(process.env.SESSION_SECRET).valid,
    dbRoleWarning: appRole.currentWarning(),
    env: envRows(),
    keys: keyRows(),
    stored,
    identity,
    callbacks: callbackRows(),
    freshnessOn: maxAgeSeconds() > 0,
    mediaStore: false, // ফাইল আপলোড/মিডিয়া স্টোর অ্যাপে নেই
    policy: { kycRequired, holdHours, commissionOn: String(commission) === 'true', blocksProxy },
    admins: admins.rows[0],
    backup: { at: last ? last.created_at : null, encrypted: last ? last.encrypted === true : null, keySet: isSet('BACKUP_ENCRYPTION_KEY', 16) }
  };
}

module.exports = { build, envRows, keyRows, callbackRows, missingForLaunch };
