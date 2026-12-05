// services/casinoProviders/dbSlots.js — DB Slots / DB Duobao Electronics — "DZ" (transfer wallet).
// Everything lives in services/dbGaming (config: DB_SLOTS_* env, see .env.example).
module.exports = require('./dbGamingAdapter').create('db-slots');
