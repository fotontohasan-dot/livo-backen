// অন্যদের দেখানোর নাম: ইউজারনেম লগইনের পরিচয়, তাই পুরোটা দেখানো হয় না (sakib2026 → sa***6)।
function publicName(username) {
  const s = String(username || '');
  return s.length < 4 ? `${s.slice(0, 1)}***` : `${s.slice(0, 2)}***${s.slice(-1)}`;
}

/** সারিগুলোর username ঢেকে দেয়; নিজেরটা (ownId) পুরো থাকে। মূল সারি বদলায় না। */
function withPublicNames(rows, { idKey = 'id', ownId = null } = {}) {
  return rows.map((r) => (ownId !== null && Number(r[idKey]) === Number(ownId) ? r : { ...r, username: publicName(r.username) }));
}

module.exports = { publicName, withPublicNames };
