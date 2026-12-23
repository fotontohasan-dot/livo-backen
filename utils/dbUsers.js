// utils/dbUsers.js — অ্যাপ সীমিত ডাটাবেস ইউজারে চলছে কি না
/** অ্যাপের ইউজার মালিক ইউজারের থেকে আলাদা হলে তার নাম, নইলে null */
function limitedUser(env = process.env) {
  const owner = (env.MIGRATION_DATABASE_URL || '').trim();
  if (!owner || !env.DATABASE_URL) return null;
  const user = (url) => decodeURIComponent(new URL(url).username);
  const name = user(env.DATABASE_URL);
  return name && name !== user(owner) ? name : null;
}

module.exports = { limitedUser };
