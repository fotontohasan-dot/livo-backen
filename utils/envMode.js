// utils/envMode.js
// Boot-time environment classification, fail-closed: anything that is not
// explicitly development or test is treated as production. A deploy that
// forgets NODE_ENV (or typos it) must not silently get development
// behaviour such as a random session secret or warning-only validation.
function isProductionEnv(env = process.env) {
  const mode = String((env && env.NODE_ENV) || '').trim().toLowerCase();
  return mode !== 'development' && mode !== 'test';
}
module.exports = { isProductionEnv };
