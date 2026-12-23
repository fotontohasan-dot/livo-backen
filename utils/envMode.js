// utils/envMode.js
// Boot-time environment classification, fail-closed: anything that is not
// explicitly development or test is treated as production. A deploy that
// forgets NODE_ENV (or typos it) must not silently get development
// behaviour such as a random session secret or warning-only validation.
function isProductionEnv(env = process.env) {
  const mode = String((env && env.NODE_ENV) || '').trim().toLowerCase();
  return mode !== 'development' && mode !== 'test';
}
// Boot: write the decision back to NODE_ENV, so every later === 'production'
// check (cookies, backups, provider rules) agrees with it. A staging value
// moves to APP_ENV, which is where the staging rules look first.
function normalizeNodeEnv(env = process.env) {
  if (!isProductionEnv(env) || env.NODE_ENV === 'production') return;
  if (String(env.NODE_ENV || '').trim().toLowerCase() === 'staging' && !env.APP_ENV) env.APP_ENV = 'staging';
  env.NODE_ENV = 'production';
}
module.exports = { isProductionEnv, normalizeNodeEnv };
