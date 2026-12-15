// services/betStatus.js — বেটের status → ট্যাব-গ্রুপ (এক জায়গায়)। অজানা status 'other'-এ যায়,
// 'open'-এ নয় (আগে অজানা মান খোলা বাজি হিসেবে দেখাত)।
const STATUS_GROUPS = {
  open: ['pending'],
  won: ['won'],
  lost: ['lost'],
  void: ['void', 'cancelled', 'canceled', 'refunded']
};
const KNOWN = Object.values(STATUS_GROUPS).flat();

function statusGroup(status) {
  const st = String(status == null ? 'pending' : status).toLowerCase();
  for (const [g, list] of Object.entries(STATUS_GROUPS)) if (list.includes(st)) return g;
  return 'other';
}

// ট্যাব → নির্দিষ্ট SQL (মান কখনো রিকোয়েস্ট থেকে নয়)। col = status কলামের নাম।
function statusSql(group, col) {
  const q = (arr) => arr.map((s) => `'${s}'`).join(',');
  if (STATUS_GROUPS[group]) return `AND ${col} IN (${q(STATUS_GROUPS[group])})`;
  if (group === 'other') return `AND ${col} NOT IN (${q(KNOWN)})`;
  return '';
}

module.exports = { STATUS_GROUPS, KNOWN_STATUSES: KNOWN, statusGroup, statusSql };
