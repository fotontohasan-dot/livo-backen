// GET /api/admin/scorpio/images — কোন গেমের ছবি কেন আসে না (শুধু পড়া)
jest.mock('../../services/scorpio/config', () => ({
  readConfig: () => ({ providerIds: [] }),
  configProblems: () => []
}));
jest.mock('../../services/scorpio/api', () => ({
  providerList: async () => [{ providerId: 1, providerName: 'JILI', status: 1 }, { providerId: 2, providerName: 'Off', status: 0 }],
  gameList: async () => [
    { gameID: 1, gameName: 'Good', gameImage: 'https://img.example.com/a.png' },
    { gameID: 2, gameName: 'None', gameImage: '' },
    { gameID: 3, gameName: 'Space', gameImage: 'https://img.example.com/Super Ace.png' },
    { gameID: 4, gameName: 'Http', gameImage: 'http://img.example.com/b.png' }
  ]
}));
jest.mock('../../db', () => ({ pool: { query: async () => ({ rows: [{ n: 4, no_thumb: 2 }] }) } }));

const express = require('express');
const request = require('supertest');

test('প্রতিটা স্টুডিওর ছবির অবস্থা গোনে, নমুনা দেয়, বন্ধ স্টুডিও বাদ', async () => {
  const app = express();
  app.use('/x', require('../../routes/scorpioAdmin'));
  const res = await request(app).get('/x/images');
  expect(res.body.success).toBe(true);
  expect(res.body.studios).toHaveLength(1);
  const s = res.body.studios[0];
  expect(s).toMatchObject({ studio: 'JILI', games: 4, ok: 1, noImage: 1, rejected: 1, httpOnly: 1 });
  expect(s.samples.rejected[0]).toEqual({ name: 'Space', image: 'https://img.example.com/Super Ace.png' });
  expect(s.hosts['img.example.com']).toBe(3);
  expect(res.body.db).toEqual({ games: 4, withoutImage: 2 });
});
