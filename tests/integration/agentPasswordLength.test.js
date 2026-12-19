// এজেন্ট আর এজেন্ট-ইউজারের পাসওয়ার্ড সর্বনিম্ন ৬ অক্ষর (মালিকের সিদ্ধান্ত)। সাধারণ ইউজারের নিয়ম বদলায় না।
const { pool } = require('../../db');
const agentsSvc = require('../../services/agents');
const { validatePassword } = require('../../utils/passwordPolicy');

const agentIds = [];
const userIds = [];
const name = (p) => `${p}${Date.now().toString(36)}${Math.random().toString(36).slice(2, 5)}`;

afterAll(async () => {
  for (const id of userIds) await pool.query('DELETE FROM users WHERE id = $1', [id]).catch(() => {});
  for (const id of agentIds) await pool.query('DELETE FROM agents WHERE id = $1', [id]).catch(() => {});
});

test('agent: 6 characters accepted, 5 rejected with the 6-character message', async () => {
  const a = await agentsSvc.createAgent({ username: name('ag'), password: 'abc123' });
  agentIds.push(a.id);
  await expect(agentsSvc.createAgent({ username: name('ag'), password: 'ab123' }))
    .rejects.toMatchObject({ message: 'agent_password_min_length' });
  await agentsSvc.setPassword(a.id, 'xyz789');
});

test('agent user: 6 characters accepted, 5 rejected', async () => {
  const a = await agentsSvc.createAgent({ username: name('ag'), password: 'abc123' });
  agentIds.push(a.id);
  const u = await agentsSvc.createAgentUser(a.id, { username: name('pu'), password: 'qwe456' });
  userIds.push(u.id);
  await expect(agentsSvc.createAgentUser(a.id, { username: name('pu'), password: 'qw456' }))
    .rejects.toMatchObject({ message: 'agent_password_min_length' });
  await agentsSvc.setUserPassword(a.id, u.id, 'zxc321');
});

test('normal users: same 6-character minimum as agent users', () => {
  expect(validatePassword('abc12').valid).toBe(false);
  expect(validatePassword('abc123').valid).toBe(true);
  expect(validatePassword('123456').valid).toBe(true);
});
