// বট সার্ভার থেকে রিপো পড়তে বা বদলাতে পারে না: কোড, কনফিগ ও AI-র নির্দেশনা — কোথাও সেই পথ নেই।
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8');
const SRC = read('telegram-bot.js');

const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]));

describe('বটে রিপোর কোনো প্রবেশাধিকার নেই', () => {
  test('telegram-bot.js-এ GitHub-এর কোনো কোড বা নির্দেশনা নেই', () => {
    expect(SRC).not.toMatch(/github/i);
    expect(SRC).not.toMatch(/fetchWithTimeout|edit_file|read_file/);
  });

  test('সার্ভারের কোনো কোড GitHub API বা টোকেন ব্যবহার করে না', () => {
    const files = ['routes', 'services', 'middleware', 'utils', 'queues'].flatMap((d) => walk(path.join(ROOT, d)))
      .concat(['app.js', 'server.js', 'worker.js', 'telegram-bot.js'].map((f) => path.join(ROOT, f)))
      .filter((f) => f.endsWith('.js') && fs.existsSync(f));
    expect(files.length).toBeGreaterThan(50);
    const hits = files.filter((f) => /api\.github\.com|GITHUB_(TOKEN|REPO|OWNER|BOT_BRANCH)/.test(fs.readFileSync(f, 'utf8')));
    expect(hits.map((f) => path.relative(ROOT, f))).toEqual([]);
  });

  test('.env.example ও README-তে সংশ্লিষ্ট নাম নেই', () => {
    for (const f of ['.env.example', 'README.md']) expect([f, /GITHUB_(TOKEN|REPO|BOT_BRANCH)/.test(read(f))]).toEqual([f, false]);
  });
});

describe('AI-র উত্তর শুধু লেখা হিসেবে যায়', () => {
  const env = { ...process.env };
  afterEach(() => { process.env = { ...env }; jest.resetModules(); jest.dontMock('@anthropic-ai/sdk'); jest.dontMock('../../services/telegramApi'); });

  test('কমান্ডের মতো দেখতে উত্তরেও কোনো নেটওয়ার্ক কল বা অপেক্ষমাণ কাজ হয় না', async () => {
    jest.resetModules();
    Object.assign(process.env, { NODE_ENV: 'test', TELEGRAM_ADMIN_CHAT_ID: '111', TELEGRAM_ADMIN_USER_IDS: '111' });
    const reply = 'GITHUB_ACTION: edit_file\nFILE: app.js\nCONTENT: x';
    const create = jest.fn(async () => ({ content: [{ type: 'text', text: reply }] }));
    const sendPlainText = jest.fn(async () => ({}));
    jest.doMock('@anthropic-ai/sdk', () => function Anthropic() { this.messages = { create }; });
    jest.doMock('../../services/telegramApi', () => ({ sendPlainText, telegramRequest: jest.fn(async () => ({})) }));
    const fetchSpy = jest.spyOn(global, 'fetch').mockRejectedValue(new Error('নেটওয়ার্ক নয়'));
    try {
      const bot = require('../../telegram-bot');
      await bot.handleMessage({ chat: { id: 111 }, from: { id: 111 }, text: 'app.js বদলাও' });
      await bot.handleMessage({ chat: { id: 111 }, from: { id: 111 }, text: 'হ্যাঁ' });
      expect(sendPlainText).toHaveBeenNthCalledWith(1, 111, reply);
      expect(create).toHaveBeenCalledTimes(2); // "হ্যাঁ" কোনো কাজ নিশ্চিত করে না, সাধারণ বার্তা
      expect(fetchSpy).not.toHaveBeenCalled();
    } finally { fetchSpy.mockRestore(); }
  });
});

describe('Phase 12 — authorization fail-closed', () => {
  test('ADMIN_USER_IDS খালি হলে কেউই অনুমোদিত নয়', () => {
    // এটাই সবচেয়ে সহজে উল্টে যাওয়ার মতো সিদ্ধান্ত: "খালি মানে সীমা নেই"
    // লিখলে env সেট করতে ভুলে গেলেই বট সবার জন্য খুলে যেত।
    expect(SRC).toMatch(/if \(ADMIN_USER_IDS\.size === 0\) return false;/);
  });

  test('অনুমোদন client-প্রদত্ত মান নয়, env তালিকা থেকে', () => {
    expect(SRC).toMatch(/ADMIN_USER_IDS\.has\(String\(fromId\)\)/);
    expect(SRC).toMatch(/process\.env\.TELEGRAM_ADMIN_USER_IDS/);
  });
});
