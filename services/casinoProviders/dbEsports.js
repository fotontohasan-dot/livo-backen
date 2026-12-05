// services/casinoProviders/dbEsports.js — DB eSports (transfer wallet).
// Everything lives in services/dbGaming (config: DB_ESPORTS_* env, see .env.example).
module.exports = require('./dbGamingAdapter').create('db-esports');
