// টার্নওভার ঠিক ১০০% হলে এন্ট্রি বন্ধ হতে হবে, নইলে উইথড্র আটকে থাকে (services/turnover.js addTurnover)
const { pool } = require('../../db');
const { runAs } = require('../../services/dbContext');
const { addTurnover } = require('../../services/turnover');

let user;
beforeAll(async () => { user = (await pool.query("INSERT INTO users (username, password, phone, coins) VALUES ($1, 'x', $2, 0) RETURNING id", [`tr${Date.now()}`, `016${String(Date.now()).slice(-8)}`])).rows[0].id; });
afterAll(async () => { for (const t of ['turnover_events', 'deposit_turnovers']) await runAs('job', () => pool.query(`DELETE FROM ${t} WHERE user_id = $1`, [user])); await pool.query('DELETE FROM users WHERE id = $1', [user]); await pool.end(); });

test.each([["1021.39","1.11","0.33"],["1042.78","2.22","0.66"],["1057.04","2.96","0.88"],["1114.08","5.92","1.76"]])('বাকি %s − %s − %s পুরোটা পূরণ হলে completed', (required, sports, casino) => runAs('job', async () => {
  const id = (await pool.query("INSERT INTO deposit_turnovers (user_id, deposit_amount, bonus_amount, multiplier, required, sports_done, casino_done, status, created_at) VALUES ($1,100,0,2,$2,$3,$4,'active',NOW() - INTERVAL '1 day') RETURNING id", [user, required, sports, casino])).rows[0].id;
  await addTurnover(user, 'sports', 100000, { ref: `bet:r${id}`, odds: 2 });
  const row = (await pool.query('SELECT status, sports_done + casino_done = required AS full FROM deposit_turnovers WHERE id = $1', [id])).rows[0];
  expect(row).toEqual({ status: 'completed', full: true });
}));
