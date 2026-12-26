// কার্ড মোছার পর কার্ডের পাতাতেই ফেরে। Express 5-এ res.redirect('back') আক্ষরিক "back" ঠিকানায় পাঠাত।
const express = require('express');
const request = require('supertest');
const { redirectBack } = require('../../utils/redirectBack');
const fs = require('fs');
const path = require('path');

test("কোনো রুটে res.redirect('back') নেই", () => {
  const dir = path.join(__dirname, '../../routes');
  const bad = fs.readdirSync(dir).filter((f) => /redirect\(\s*['"]back['"]/.test(fs.readFileSync(path.join(dir, f), 'utf8')));
  expect(bad).toEqual([]);
});
test('নিজের সাইটের আগের পাতায় ফেরে, অন্য সাইটে নয়', async () => {
  const app = express();
  app.post('/profile/cards/delete/1', (req, res) => redirectBack(req, res, '/profile/cards'));
  const go = (ref) => request(app).post('/profile/cards/delete/1').set('Host', 'site.test').set('Referer', ref);
  expect((await go('http://site.test/profile/cards?from=withdraw')).headers.location).toBe('/profile/cards?from=withdraw');
  expect((await go('https://evil.example/x')).headers.location).toBe('/profile/cards');
  expect((await request(app).post('/profile/cards/delete/1')).headers.location).toBe('/profile/cards');
});
