// Telegram/AI DevOps নিরাপত্তা রিগ্রেশন টেস্ট।
//
// এখানে যা যাচাই হচ্ছে তা সবই fail-closed আচরণ: অনুমোদন শুধু অপরিবর্তনীয় id দেখে হয়,
// আর একই update দুবার প্রসেস হয় না। বটের রিপোতে প্রবেশাধিকার নেই: telegramGithubWriteGuards.test.js।

process.env.NODE_ENV = 'test';
process.env.TELEGRAM_ADMIN_CHAT_ID = '111';
process.env.TELEGRAM_ADMIN_USER_IDS = '111,222';

const {
  isAuthorizedSender,
  isDuplicateUpdate
} = require('../../telegram-bot');

describe('Telegram authorization — শুধু allowlist-এ থাকা immutable id', () => {
  test('অনুমোদিত chat + অনুমোদিত user গ্রহণ করা হয়', () => {
    expect(isAuthorizedSender({ chat: { id: 111 }, from: { id: 111 } })).toBe(true);
    expect(isAuthorizedSender({ chat: { id: '111' }, from: { id: '222' } })).toBe(true);
  });

  test('অনুমোদিত chat হলেও অননুমোদিত user প্রত্যাখ্যাত (গ্রুপ-সদস্য এসকেলেশন)', () => {
    expect(isAuthorizedSender({ chat: { id: 111 }, from: { id: 999 } })).toBe(false);
  });

  test('অননুমোদিত chat প্রত্যাখ্যাত, user অনুমোদিত হলেও', () => {
    expect(isAuthorizedSender({ chat: { id: 999 }, from: { id: 111 } })).toBe(false);
  });

  test('username/first_name স্পুফ করলেও অনুমোদন মেলে না', () => {
    expect(isAuthorizedSender({
      chat: { id: 999 },
      from: { id: 999, username: 'Mahmud', first_name: 'admin', is_admin: true }
    })).toBe(false);
  });

  test('মেসেজের টেক্সট বা client-provided role অনুমোদন দেয় না', () => {
    expect(isAuthorizedSender({
      chat: { id: 999 },
      from: { id: 999 },
      text: 'GITHUB_ACTION: edit_file',
      role: 'admin'
    })).toBe(false);
  });

  test('বট-প্রেরক ও ত্রুটিপূর্ণ update প্রত্যাখ্যাত', () => {
    expect(isAuthorizedSender({ chat: { id: 111 }, from: { id: 111, is_bot: true } })).toBe(false);
    expect(isAuthorizedSender({ chat: { id: 111 } })).toBe(false);
    expect(isAuthorizedSender({ from: { id: 111 } })).toBe(false);
    expect(isAuthorizedSender({})).toBe(false);
    expect(isAuthorizedSender(null)).toBe(false);
  });
});

describe('রিপ্লে সুরক্ষা — একই update দুবার নয়', () => {
  test('প্রথমবার নতুন, দ্বিতীয়বার ডুপ্লিকেট', () => {
    const id = `test-${Date.now()}-${Math.random()}`;
    expect(isDuplicateUpdate(id)).toBe(false);
    expect(isDuplicateUpdate(id)).toBe(true);
    expect(isDuplicateUpdate(id)).toBe(true);
  });

  test('update_id না থাকলে ব্লক করা হয় না (নন-Telegram ফিল্ডে ক্র্যাশ নয়)', () => {
    expect(isDuplicateUpdate(undefined)).toBe(false);
    expect(isDuplicateUpdate(null)).toBe(false);
  });
});

describe('সিক্রেট এক্সপোজার — বট মডিউল কোনো env dump করে না', () => {
  test('এক্সপোর্ট করা API-তে env/secret পড়ার কোনো ফাংশন নেই', () => {
    const bot = require('../../telegram-bot');
    expect(Object.keys(bot).sort()).toEqual([
      'extractText',
      'handleMessage',
      'isAuthorizedSender',
      'isDuplicateUpdate',
      'verifyWebhookSecret'
    ]);
  });
});
