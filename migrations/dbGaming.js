// migrations/dbGaming.js
// Applies migrations/db_gaming.sql. Called from migrations.js (inside the global
// migration advisory lock, on the single migration connection).
const fs = require('fs');
const path = require('path');

const SQL_FILE = path.join(__dirname, 'db_gaming.sql');

async function applyDbGamingMigrations(pool) {
  // No bind parameters → simple query protocol, several statements in one call.
  await pool.query(fs.readFileSync(SQL_FILE, 'utf8'));
  console.log('✅ db gaming tables ready');
}

module.exports = { applyDbGamingMigrations, SQL_FILE };
