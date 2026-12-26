// পাতার আসল ফর্ম: লুকানো ঘর + টিক-ঘর একই নামে। আগে টিক দিলেও নোটিফিকেশন বন্ধ হয়ে যেত, আর "মুছুন" বোতাম কাজ করত না।
const express = require('express');
const request = require('supertest');

jest.mock('../../middleware/auth', () => ({ isAdmin: (req, res, next) => next() }));
jest.mock('../../services/rbac', () => ({ requirePermission: () => (req, res, next) => next() }));
jest.mock('../../middleware/requireAdmin2FA', () => ({ requireAdmin2FA: () => [(req, res, next) => next()] }));
jest.mock('../../services/telegramNotifications', () => ({ notifySecurityEvent: jest.fn().mockResolvedValue({}) }));
jest.mock('../../services/auditLog', () => ({ logAdminAction: jest.fn().mockResolvedValue(), logEvent: jest.fn().mockResolvedValue() }));
jest.mock('../../services/telegramConfig', () => ({ ...jest.requireActual('../../services/telegramConfig'), saveConfig: jest.fn().mockResolvedValue({ changed: [] }) }));

const { saveConfig } = require('../../services/telegramConfig');
const app = express();
app.use(express.urlencoded({ extended: true }));
app.use((req, res, next) => { req.session = { user: { id: 1, username: 'a' } }; req.t = (k) => k; next(); });
app.use('/admin/telegram', require('../../routes/adminTelegram'));
const send = (path, body) => request(app).post(`/admin/telegram/${path}`).type('form').send(body);

beforeEach(() => saveConfig.mockClear());

test.each([['enabled=false&enabled=true', true], ['enabled=false', false]])('%s → %s', async (body, enabled) => {
  const r = await send('settings', `${body}&chat_id=&categories[deposit]=true`);
  expect(r.headers.location).toBe('/admin/telegram?saved=1');
  expect(saveConfig.mock.calls[0][0]).toMatchObject({ enabled, categories: { deposit: true, withdraw: false } });
});

test('মুছুন বোতাম', async () => {
  const r = await send('token', 'action=set&bot_token=&action=clear');
  expect(r.headers.location).toBe('/admin/telegram?saved=1');
  expect(saveConfig.mock.calls[0][0]).toEqual({ botToken: null });
});
