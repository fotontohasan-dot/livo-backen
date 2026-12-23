// এজেন্ট আর এজেন্ট-ইউজারের পাসওয়ার্ড নিয়ম: এজেন্ট ১৪ অক্ষর (অ্যাডমিনের মতো), এজেন্ট-ইউজার ৮ (সাধারণ ইউজারের মতো)।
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

test('agent: 14 characters accepted, 13 rejected with the length message', async () => {
  const a = await agentsSvc.createAgent({ username: name('ag'), password: 'kmp91234567023' });
  agentIds.push(a.id);
  await expect(agentsSvc.createAgent({ username: name('ag'), password: 'kmp9123456702' }))
    .rejects.toMatchObject({ message: 'profile_password_min_length_admin' });
  await expect(agentsSvc.setPassword(a.id, 'xyz7890125563')).rejects.toMatchObject({ message: 'profile_password_min_length_admin' });
  await agentsSvc.setPassword(a.id, 'xyz78901255634');
});

test('agent user: 8 characters accepted, 7 rejected', async () => {
  const a = await agentsSvc.createAgent({ username: name('ag'), password: 'kmp91234567023' });
  agentIds.push(a.id);
  const u = await agentsSvc.createAgentUser(a.id, { username: name('pu'), password: 'qwe45678' });
  userIds.push(u.id);
  await expect(agentsSvc.createAgentUser(a.id, { username: name('pu'), password: 'qwe4567' }))
    .rejects.toMatchObject({ message: 'agent_password_min_length' });
  await agentsSvc.setUserPassword(a.id, u.id, 'zxc32145');
});

test('normal users: same 8-character minimum as agent users', () => {
  expect(validatePassword('abc1234').valid).toBe(false);
  expect(validatePassword('kmp12945').valid).toBe(true);
  expect(validatePassword('12345678').reason).toBe('auth_password_common');
});
