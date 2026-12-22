// services/rbac.js
// ---------------------------------------------------------------------------
// Role & Permission Management (RBAC)। বিদ্যমান users.role ('admin'/'user') এবং
// middleware/auth.js-এর isAdmin গেট সম্পূর্ণ অপরিবর্তিত রাখা হয়েছে — এটাই এখনো
// admin panel-এ ঢোকার মূল/প্রথম গেট (backward compatible)। এই ফাইলের
// requirePermission() একটা দ্বিতীয়, ঐচ্ছিক, আরও সূক্ষ্ম গেট — শুধু যেসব রুটে
// explicitly বসানো হয়েছে সেখানেই কাজ করে। কোনো admin-এর role_key সেট করা না থাকলে
// (NULL) সে super_admin-এর মতোই পূর্ণ অ্যাক্সেস পায় — অর্থাৎ role_key ফিচার চালুর
// আগে যত admin অ্যাকাউন্ট ছিল, তাদের অ্যাক্সেসে কোনো পরিবর্তন হয় না।
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const cache = require('./cache');
// এই ফাইলের throw করা প্রতিটা এরর ইচ্ছাকৃত, অ্যাডমিনকে দেখানোর জন্য লেখা বাংলা ভ্যালিডেশন
// বার্তা — তাই PublicError। রুটের catch ব্লক publicMessage() দিয়ে শুধু এগুলোই পাস করে,
// একই try-এর ভেতরে ঘটা pg/ইন্টারনাল এরর জেনেরিক বার্তায় চাপা পড়ে।
const { PublicError } = require('../utils/safeError');
const { tr } = require('../utils/i18n');

// ==================== Permission Catalog ====================
// key -> { label, group } — Admin UI-এর Permission Matrix এই লিস্ট থেকেই তৈরি হয়।
// নতুন ফিচারের জন্য নতুন permission লাগলে শুধু এখানে একটা এন্ট্রি যোগ করলেই চলবে।
const PERMISSIONS = {
  dashboard_view: { label: 'ড্যাশবোর্ড দেখা', group: 'General' },
  users_view: { label: 'ইউজার তালিকা দেখা', group: 'Users' },
  users_edit: { label: 'ইউজার তথ্য এডিট', group: 'Users' },
  users_ban: { label: 'ইউজার ব্যান/আনব্যান', group: 'Users' },
  users_delete: { label: 'ইউজার ডিলিট', group: 'Users' },
  payments_view: { label: 'পেমেন্ট রিকোয়েস্ট দেখা', group: 'Payments' },
  payments_approve: { label: 'ডিপোজিট/উইথড্র অনুমোদন', group: 'Payments' },
  deposit_reverse: { label: 'অনুমোদিত ডিপোজিট হাতে রিভার্স (কারণ বাধ্যতামূলক)', group: 'Payments' },
  payments_reject: { label: 'ডিপোজিট/উইথড্র বাতিল', group: 'Payments' },
  payment_methods_manage: { label: 'ডিপোজিট অ্যাকাউন্ট/পেমেন্ট মেথড ম্যানেজমেন্ট', group: 'Payments' },
  withdrawal_window_manage: { label: 'উইথড্র সময়সূচি ম্যানেজমেন্ট', group: 'Payments' },
  kyc_view: { label: 'KYC রিকোয়েস্ট দেখা', group: 'KYC' },
  kyc_approve: { label: 'KYC অনুমোদন', group: 'KYC' },
  kyc_reject: { label: 'KYC বাতিল', group: 'KYC' },
  support_view: { label: 'সাপোর্ট টিকিট দেখা', group: 'Support' },
  tickets_verify: { label: 'টিকেট যাচাই', group: 'Support' },
  support_reply: { label: 'সাপোর্ট টিকিটে রিপ্লাই', group: 'Support' },
  games_manage: { label: 'গেমস ম্যানেজমেন্ট', group: 'Content' },
  matches_manage: { label: 'ম্যাচ/টুর্নামেন্ট ম্যানেজমেন্ট', group: 'Content' },
  // প্রোমোশন, ঘোষণা আর খবর — আগে এগুলো games_manage/settings_edit-এর আওতায় ছিল, যা অর্থহীন।
  // migrations.js আগের দুই permission-ধারী রোলকে এটা দেয়, যাতে কারো অ্যাক্সেস হঠাৎ না যায়।
  content_manage: { label: 'কনটেন্ট ম্যানেজমেন্ট (প্রোমোশন, ঘোষণা, খবর)', group: 'Content' },
  settings_view: { label: 'সেটিংস দেখা', group: 'Settings' },
  settings_edit: { label: 'সেটিংস এডিট (Maintenance Mode সহ)', group: 'Settings' },
  roles_manage: { label: 'Role ও Permission ম্যানেজমেন্ট', group: 'Security' },
  activity_log_view: { label: 'অ্যাক্টিভিটি লগ দেখা', group: 'Security' },
  bot_monitoring_manage: { label: 'Bot Monitoring ও IP Block/Whitelist', group: 'Security' },
  system_diagnostics_view: { label: 'System Diagnostics, Cache ও Sentry status দেখা', group: 'System' },
  system_diagnostics_manage: { label: 'Integration হাতে সাসপেন্ড/রিজিউম (Auto-Suspend)', group: 'System' },
  backups_manage: { label: 'Backup তৈরি/রিস্টোর/ডিলিট', group: 'System' },
  cron_jobs_manage: { label: 'Cron Jobs enable/disable/run', group: 'System' },
  reports_view: { label: 'রিপোর্ট/ফাইন্যান্স সামারি দেখা', group: 'Reports' },
  vip_manage: { label: 'VIP সিস্টেম ম্যানেজমেন্ট (লেভেল, বোনাস, অ্যানালিটিক্স)', group: 'Content' },
  bonus_manage: { label: 'বোনাস ম্যানেজমেন্ট ও টার্নওভার সেটিং (বোনাস দেওয়া/বাতিল, turnover_* সেটিং)', group: 'Content' },
  agents_manage: { label: 'এজেন্ট ম্যানেজমেন্ট (এজেন্ট তৈরি, ব্যালেন্স দেওয়া/কাটা, ব্লক)', group: 'Users' },
};

function permissionGroups() {
  const groups = {};
  for (const [key, meta] of Object.entries(PERMISSIONS)) {
    if (!groups[meta.group]) groups[meta.group] = [];
    groups[meta.group].push({ key, label: meta.label });
  }
  return groups;
}

// ==================== Role লুকআপ (ক্যাশড, ৩০ সেকেন্ড) ====================
async function getRoleByKey(key) {
  if (!key) return null;
  return cache.getOrSet(`role:${key}`, 30, async () => {
    const r = await pool.query('SELECT * FROM roles WHERE key = $1', [key]);
    return r.rows[0] || null;
  });
}

// Role-definition cache invalidation. The user->role mapping itself is read
// fresh from `users` on every request, but the cached role definition must
// still be dropped immediately on any role change/demotion so no instance
// serves a stale permission set for the old or new role.
async function invalidateRoleCache(...keys) {
  for (const key of [...new Set(keys.filter(Boolean))]) {
    try { await cache.del(`role:${key}`); } catch (e) { /* DB re-read still gates */ }
  }
}

async function getUserPermissions(userId) {
  const r = await pool.query('SELECT role, role_key, is_banned, deleted_at FROM users WHERE id = $1', [userId]);
  const row = r.rows[0];
  if (!row) return { isSuperAdmin: false, permissions: {} };
  // A retained role_key must never grant permissions on its own: demoted,
  // banned or deleted accounts lose every RBAC permission immediately,
  // regardless of what the session or role_key still says.
  if (row.role !== 'admin' || row.is_banned || row.deleted_at) {
    return { isSuperAdmin: false, permissions: {} };
  }

  // role_key সেট না থাকা admin = super_admin-সমতুল্য (backward compatible ডিফল্ট)
  if (!row.role_key) return { isSuperAdmin: row.role === 'admin', permissions: {} };

  const role = await getRoleByKey(row.role_key);
  if (!role) return { isSuperAdmin: false, permissions: {} };
  return { isSuperAdmin: role.key === 'super_admin', permissions: role.permissions || {} };
}

async function hasPermission(userId, permKey) {
  const { isSuperAdmin, permissions } = await getUserPermissions(userId);
  if (isSuperAdmin) return true;
  return permissions[permKey] === true;
}

/**
 * Express middleware factory। এই middleware বসানো রুটগুলোতে অতিরিক্ত সূক্ষ্ম-নিয়ন্ত্রণ যোগ হয়,
 * কিন্তু isAdmin গেট (role==='admin') আগে থেকেই পার হতে হবে (এটা তার বিকল্প না, সংযোজন)।
 * অনুমতি না থাকলে 403 + admin_logs-এ "UNAUTHORIZED_ACCESS" হিসেবে লগ হয়।
 */
function requirePermission(permKey) {
  return async function (req, res, next) {
    try {
      if (!req.session || !req.session.user) return res.redirect('/admin/login');
      const allowed = await hasPermission(req.session.user.id, permKey);
      if (allowed) return next();

      // routes/admin.js-এর logAdminAction এক্সপোর্ট করা নেই (module.exports = router মাত্র), তাই সেই
      // ফাইল স্পর্শ না করে এখানে সরাসরি admin_logs-এ লগ করা হচ্ছে। এটা services/queue.js-এর PG queue না,
      // queues/enqueueActivityLog() ব্যবহার করা হয়নি — সেটা সবসময় activity_logs টেবিলে লেখে (queued হোক
      // বা inline fallback হোক, দুই ক্ষেত্রেই), admin_logs-এ না — যা Admin প্যানেলের Activity Log পাতা
      // (routes/admin.js-এর SELECT ... FROM admin_logs) কখনো দেখাত না। তাই সরাসরি admin_logs-এ ইনসার্ট করা হচ্ছে।
      (async () => {
        try {
          await pool.query(
            `INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1,$2,$3,$4,$5)`,
            [req.session.user.id, req.session.user.username, 'UNAUTHORIZED_ACCESS',
             `প্রয়োজনীয় permission ছাড়া অ্যাক্সেসের চেষ্টা: ${permKey} (${req.method} ${require('../utils/redactUrl').redactUrl(req.originalUrl)})`, req.ip]
          );
        } catch (e) { console.error('UNAUTHORIZED_ACCESS log error:', e.message); }
      })();

      if (req.path.includes('/api/') || (req.originalUrl || '').startsWith('/payment/admin/')) {
        return res.status(403).json({ success: false, error: tr(req, 'rbac_permission_denied') });
      }
      req.flash && req.flash('error', tr(req, 'rbac_permission_denied_x'));
      return res.redirect('/admin');
    } catch (err) {
      console.error('requirePermission error:', err.message);
      return res.status(500).send('Permission check failed');
    }
  };
}

/**
 * শুধু super_admin-এর জন্য — role_key দেওয়া কোনো নির্দিষ্ট permission নয়, কারণ role='admin'
 * বসিয়ে role_key NULL রেখে দেওয়াটাই (getUserPermissions()-এ) super_admin-সমতুল্য অ্যাক্সেস দেয়।
 * আগে /admin/settings/admins/promote শুধু requirePermission('roles_manage') দিয়ে গার্ড করা
 * ছিল — অর্থাৎ শুধু "Role ও Permission ম্যানেজমেন্ট" পারমিশন পাওয়া একজন সীমিত অ্যাডমিনও যেকোনো
 * ইউজারকে (নিজের একটা alt অ্যাকাউন্ট সহ) role_key ছাড়া admin বানিয়ে নিজের জন্য পূর্ণ
 * super_admin অ্যাক্সেস তৈরি করে নিতে পারতেন — RBAC-এর least-privilege সীমা পুরোপুরি
 * পাশ কাটিয়ে। যে রুট role_key=NULL দিয়ে অ্যাডমিন বানায়, সেটা তাই এখন সরাসরি isSuperAdmin
 * চেক করে, কোনো permission key দিয়ে নয়।
 */
function requireSuperAdmin() {
  return async function (req, res, next) {
    try {
      if (!req.session || !req.session.user) return res.redirect('/admin/login');
      const { isSuperAdmin } = await getUserPermissions(req.session.user.id);
      if (isSuperAdmin) return next();

      (async () => {
        try {
          await pool.query(
            `INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1,$2,$3,$4,$5)`,
            [req.session.user.id, req.session.user.username, 'UNAUTHORIZED_ACCESS',
             `super_admin ছাড়া অ্যাক্সেসের চেষ্টা: (${req.method} ${require('../utils/redactUrl').redactUrl(req.originalUrl)})`, req.ip]
          );
        } catch (e) { console.error('UNAUTHORIZED_ACCESS log error:', e.message); }
      })();

      if (req.path.includes('/api/')) {
        return res.status(403).json({ success: false, error: tr(req, 'rbac_super_admin_required') });
      }
      req.flash && req.flash('error', tr(req, 'rbac_super_admin_required_x'));
      return res.redirect('/admin');
    } catch (err) {
      console.error('requireSuperAdmin error:', err.message);
      return res.status(500).send('Permission check failed');
    }
  };
}

// ==================== Role CRUD ====================
async function listRoles() {
  const r = await pool.query(`
    SELECT r.*, COUNT(u.id)::int AS user_count
    FROM roles r LEFT JOIN users u ON u.role_key = r.key
    GROUP BY r.id ORDER BY r.is_system DESC, r.name ASC
  `);
  return r.rows;
}

async function getRole(idOrKey) {
  const r = await pool.query('SELECT * FROM roles WHERE id::text = $1 OR key = $1', [String(idOrKey)]);
  return r.rows[0] || null;
}

function sanitizeKey(name) {
  return String(name || '').trim().toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '').slice(0, 50);
}

// K10: এই permission শুধু super_admin রোলের — অন্য কোনো রোলে (তৈরি/সম্পাদনা/ক্লোন/bulk/import) বসতে পারে না।
const SUPER_ADMIN_ONLY_PERMISSIONS = ['system_diagnostics_manage', 'agents_manage'];
function stripSuperAdminOnly(permissions, roleKey) {
  if (roleKey === 'super_admin') return permissions || {};
  const out = { ...(permissions || {}) };
  for (const k of SUPER_ADMIN_ONLY_PERMISSIONS) delete out[k];
  return out;
}

async function createRole({ name, description, permissions }) {
  const key = sanitizeKey(name);
  if (!key) throw new PublicError('সঠিক Role নাম দিন।');
  const existing = await pool.query('SELECT 1 FROM roles WHERE key = $1', [key]);
  if (existing.rows.length) throw new PublicError('এই নামে ইতিমধ্যে একটা Role আছে।');
  const r = await pool.query(
    `INSERT INTO roles (key, name, description, is_system, permissions) VALUES ($1,$2,$3,false,$4) RETURNING *`,
    [key, name.trim(), description || null, JSON.stringify(stripSuperAdminOnly(permissions, key))]
  );
  await invalidateRoleCache(key);
  return r.rows[0];
}

async function updateRole(id, { name, description, permissions }) {
  const role = await getRole(id);
  if (!role) throw new PublicError('Role পাওয়া যায়নি।');
  // K10: super_admin-এর permission JSON সম্পাদনা করা যায় না — সবসময় সব true। আচরণ এতে বদলায় না (getUserPermissions() এই
  // JSON পড়েই না, role.key দেখে), কিন্তু রোল ম্যাট্রিক্স (roles-matrix.ejs) JSON থেকেই আঁকে, তাই আংশিক JSON বসলে ভুল "—" দেখাত।
  // অ্যাডমিন রুট আগে থেকেই সব true পাঠায়; এটা সার্ভিস-স্তরের গার্ড (সরাসরি কল/ভবিষ্যৎ রুটের জন্য)।
  const effectivePermissions = role.key === 'super_admin'
    ? Object.fromEntries(Object.keys(PERMISSIONS).map((k) => [k, true]))
    : stripSuperAdminOnly(permissions, role.key);
  const r = await pool.query(
    `UPDATE roles SET name=$2, description=$3, permissions=$4, updated_at=NOW() WHERE id=$1 RETURNING *`,
    [role.id, name || role.name, description ?? role.description, JSON.stringify(effectivePermissions)]
  );
  await invalidateRoleCache(role.key);
  return r.rows[0];
}

async function deleteRole(id) {
  const role = await getRole(id);
  if (!role) throw new PublicError('Role পাওয়া যায়নি।');
  if (role.is_system) throw new PublicError('সিস্টেম Role (Super Admin/Admin/Moderator/Support/Finance) ডিলিট করা যাবে না।');
  const usersRes = await pool.query('SELECT COUNT(*)::int AS cnt FROM users WHERE role_key = $1', [role.key]);
  if (usersRes.rows[0].cnt > 0) throw new PublicError(`এই Role-এ ${usersRes.rows[0].cnt} জন ইউজার আছে — আগে তাদের অন্য Role-এ সরান।`);
  await pool.query('DELETE FROM roles WHERE id = $1', [role.id]);
  await invalidateRoleCache(role.key);
}

async function cloneRole(id, newName) {
  const role = await getRole(id);
  if (!role) throw new PublicError('Role পাওয়া যায়নি।');
  return createRole({ name: newName || `${role.name} (Copy)`, description: role.description, permissions: role.permissions });
}

async function bulkUpdatePermission(roleIds, permKey, value) {
  const roles = [];
  for (const id of roleIds) {
    const role = await getRole(id);
    if (!role) continue;
    if (role.key === 'super_admin') continue; // Super Admin সবসময় সব permission = true, override করা যাবে না
    if (SUPER_ADMIN_ONLY_PERMISSIONS.includes(permKey)) continue; // শুধু super_admin
    const permissions = { ...(role.permissions || {}), [permKey]: value };
    await pool.query('UPDATE roles SET permissions=$2, updated_at=NOW() WHERE id=$1', [role.id, JSON.stringify(permissions)]);
    await invalidateRoleCache(role.key);
    roles.push(role.name);
  }
  return roles;
}

async function assignUserRole(userId, roleKey) {
  if (roleKey) {
    const role = await getRole(roleKey);
    if (!role) throw new PublicError('Role পাওয়া যায়নি।');
  }
  const prev = await pool.query('SELECT role_key FROM users WHERE id = $1', [userId]);
  await pool.query('UPDATE users SET role_key = $2 WHERE id = $1', [userId, roleKey || null]);
  await invalidateRoleCache(prev.rows[0] && prev.rows[0].role_key, roleKey);
}

function exportRoles(roles) {
  return roles.map(r => ({ key: r.key, name: r.name, description: r.description, is_system: r.is_system, permissions: r.permissions }));
}

async function importRoles(data) {
  if (!Array.isArray(data)) throw new PublicError('সঠিক ফরম্যাটে JSON array দিন।');
  let created = 0, updated = 0, skipped = 0;
  for (const item of data) {
    if (!item.key || !item.name) { skipped++; continue; }
    const existing = await pool.query('SELECT * FROM roles WHERE key = $1', [item.key]);
    if (existing.rows.length) {
      if (existing.rows[0].is_system) { skipped++; continue; } // সিস্টেম Role import দিয়ে ওভাররাইট করা যাবে না
      await pool.query('UPDATE roles SET name=$2, description=$3, permissions=$4, updated_at=NOW() WHERE key=$1',
        [item.key, item.name, item.description || null, JSON.stringify(stripSuperAdminOnly(item.permissions, item.key))]);
      await invalidateRoleCache(item.key);
      updated++;
    } else {
      await pool.query('INSERT INTO roles (key, name, description, is_system, permissions) VALUES ($1,$2,$3,false,$4)',
        [item.key, item.name, item.description || null, JSON.stringify(stripSuperAdminOnly(item.permissions, item.key))]);
      created++;
    }
  }
  return { created, updated, skipped };
}


// ==================== privilege escalation গার্ড ====================
//
// roles_manage permission থাকা একজন অ্যাডমিন role সম্পাদনা করতে পারে।
// কোনো সীমা না থাকলে সে নিজের role-এ *সব* permission true করে দিতে
// পারত — অর্থাৎ একটা Finance বা Support অ্যাডমিন নিজেকে কার্যত
// super admin বানিয়ে ফেলতে পারত। isSuperAdmin ফ্ল্যাগ না পেলেও সব
// permission পাওয়া কার্যত সমতুল্য।
//
// নিয়ম: super_admin ছাড়া কেউ এমন permission দিতে পারবে না যা তার
// নিজের নেই। এটাই standard "no privilege escalation" নীতি — একজন
// কেবল নিজের ক্ষমতার একটা উপসেট বিতরণ করতে পারে।
//
// @returns {string[]} যেসব permission caller দিতে পারত না
function permissionsBeyondCaller(callerPermissions, requestedPermissions) {
  const granted = [];
  for (const key of Object.keys(requestedPermissions || {})) {
    if (requestedPermissions[key] === true && callerPermissions[key] !== true) {
      granted.push(key);
    }
  }
  return granted;
}

module.exports = {
  SUPER_ADMIN_ONLY_PERMISSIONS, stripSuperAdminOnly,
  PERMISSIONS, permissionGroups,
  getUserPermissions, hasPermission, requirePermission, requireSuperAdmin,
  listRoles, getRole, createRole, updateRole, deleteRole, cloneRole,
  bulkUpdatePermission, assignUserRole, exportRoles, importRoles, invalidateRoleCache,
  permissionsBeyondCaller
};
