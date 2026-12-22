// এজেন্ট আর এজেন্ট-ইউজারের পাসওয়ার্ড সর্বনিম্ন ৮ অক্ষর — সাধারণ ইউজারের মতোই।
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

test('agent: 8 characters accepted, 7 rejected with the length message', async () => {
  const a = await agentsSvc.createAgent({ username: name('ag'), password: 'abc12345' });
  agentIds.push(a.id);
  await expect(agentsSvc.createAgent({ username: name('ag'), password: 'abc1234' }))
    .rejects.toMatchObject({ message: 'agent_password_min_length' });
  await agentsSvc.setPassword(a.id, 'xyz78901');
});

test('agent user: 8 characters accepted, 7 rejected', async () => {
  const a = await agentsSvc.createAgent({ username: name('ag'), password: 'abc12345' });
  agentIds.push(a.id);
  const u = await agentsSvc.createAgentUser(a.id, { username: name('pu'), password: 'qwe45678' });
  userIds.push(u.id);
  await expect(agentsSvc.createAgentUser(a.id, { username: name('pu'), password: 'qwe4567' }))
    .rejects.toMatchObject({ message: 'agent_password_min_length' });
  await agentsSvc.setUserPassword(a.id, u.id, 'zxc32145');
});

test('normal users: same 8-character minimum as agent users', () => {
  expect(validatePassword('abc1234').valid).toBe(false);
  expect(validatePassword('abc12345').valid).toBe(true);
  expect(validatePassword('12345678').valid).toBe(true);
});
