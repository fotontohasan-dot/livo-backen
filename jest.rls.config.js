// jest.rls.config.js — RLS চালু রেখে পুরো টেস্ট: npm run test:rls (docs/ROW_SECURITY.md)
// rls:   অ্যাপ চলে সীমিত ইউজারে, সব টেবিলের আসল policy নিয়ে; টেস্ট ফাইলের নিজের SQL মালিক-সংযোগে (tests/rls/db.js)
// owner: যেসব টেস্ট নিজে ডাটাবেস বা role বানায়, সেগুলোর মালিক-সংযোগ লাগে; সাধারণ সেটিংয়েই চলে
const fs = require('fs');
const path = require('path');
const base = require('./jest.config.js');

const MAKES_DB = /\bCREATE\s+(DATABASE|ROLE|USER)\b/i;
const files = fs.readdirSync(path.join(__dirname, 'tests'), { recursive: true }).filter((f) => f.endsWith('.test.js'));
const ownerFiles = files.filter((f) => MAKES_DB.test(fs.readFileSync(path.join(__dirname, 'tests', f), 'utf8')));

const { testEnvironment, transform, transformIgnorePatterns, moduleNameMapper, setupFiles, setupFilesAfterEnv } = base;
// দুই ভাগের একটাই globalSetup (Jest একবারই চালায়): ডাটাবেস একই
const common = { rootDir: __dirname, testEnvironment, transform, transformIgnorePatterns, globalSetup: '<rootDir>/tests/rls/globalSetup.js' };

module.exports = {
  rootDir: __dirname,
  testTimeout: base.testTimeout,
  maxWorkers: base.maxWorkers,
  workerIdleMemoryLimit: base.workerIdleMemoryLimit,
  forceExit: true,
  verbose: true,
  projects: [
    {
      ...common,
      displayName: 'rls',
      testMatch: base.testMatch,
      testPathIgnorePatterns: ['/node_modules/', ...ownerFiles.map((f) => `/tests/${f.split(path.sep).join('/').replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}$`)],
      moduleNameMapper: { ...moduleNameMapper, '^(\\.{1,2}/)+db$': '<rootDir>/tests/rls/db.js' },
      setupFiles: ['<rootDir>/tests/rls/setup.js', ...setupFiles],
      setupFilesAfterEnv: [...setupFilesAfterEnv, '<rootDir>/tests/rls/afterEnv.js']
    },
    { ...common, displayName: 'owner', testMatch: ownerFiles.map((f) => `<rootDir>/tests/${f}`), moduleNameMapper, setupFiles, setupFilesAfterEnv }
  ]
};
