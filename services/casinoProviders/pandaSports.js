// services/casinoProviders/pandaSports.js — Panda Sports (sportsbook, transfer wallet).
// Everything lives in services/dbGaming (config: PANDA_SPORTS_* env, see .env.example).
module.exports = require('./dbGamingAdapter').create('panda-sports');
