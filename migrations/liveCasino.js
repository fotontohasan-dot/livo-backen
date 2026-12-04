// migrations/liveCasino.js
// Applies migrations/live_casino.sql. Called from migrations.js (inside the
// global migration advisory lock, on the single migration connection).
const fs = require('fs');
const path = require('path');

const SQL_FILE = path.join(__dirname, 'live_casino.sql');

async function applyLiveCasinoMigrations(pool) {
  const sql = fs.readFileSync(SQL_FILE, 'utf8');
  // No bind parameters → pg uses the simple query protocol, which accepts
  // several statements in one call.
  await pool.query(sql);
  console.log('✅ live casino tables ready');
}

module.exports = { applyLiveCasinoMigrations, SQL_FILE };
