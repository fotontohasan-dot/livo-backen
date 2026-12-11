// tests/unit/dbGamingLaunchLang.test.js — Panda শুধু নিজের তালিকার ভাষা চেনে; বাকিগুলো ইংরেজি
const { launchLang } = require('../../services/dbGaming');

test('Panda: bn and unknown → en; supported kept', () => {
  expect(launchLang('panda-sports', 'bn')).toBe('en');
  expect(launchLang('panda-sports', undefined)).toBe('en');
  expect(launchLang('panda-sports', 'EN')).toBe('en');
  expect(launchLang('panda-sports', 'zh')).toBe('zh');
});

test('other providers: unchanged', () => {
  expect(launchLang('db-esports', 'bn')).toBe('bn');
});
