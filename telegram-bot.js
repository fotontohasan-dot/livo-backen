const Anthropic = require('@anthropic-ai/sdk');
const crypto = require('crypto');
const { sendPlainText, telegramRequest } = require('./services/telegramApi');
const { registerWebhook } = require('./services/telegramWebhookSetup');

const ANTHROPIC_API_KEY = process.env.ANTHROPIC_API_KEY;
const AI_MODEL = process.env.ANTHROPIC_MODEL || 'claude-opus-4-6';

// ==================== নিরাপত্তা: Webhook যাচাইকরণ ====================
// Telegram প্রতিটি webhook request-এ এই secret token header হিসেবে পাঠাবে
// (setWebhook কল করার সময় এই একই token Telegram-কে জানিয়ে দেওয়া হয়)।
// header না থাকলে/না মিললে বুঝতে হবে request Telegram থেকে আসেনি।
const WEBHOOK_SECRET = process.env.TELEGRAM_WEBHOOK_SECRET || null;
if (!WEBHOOK_SECRET) {
  console.warn('⚠️ TELEGRAM_WEBHOOK_SECRET সেট করা নেই — নিরাপত্তার জন্য বট কোনো webhook request গ্রহণ করবে না (fail-closed)। .env-এ TELEGRAM_WEBHOOK_SECRET সেট করুন (যেমন: openssl rand -hex 24)।');
}

// শুধুমাত্র এই chat ID থেকে আসা মেসেজ প্রসেস হবে (admin/Mahmud-এর Telegram chat id)।
// সেট না থাকলে বট fail-closed থাকবে — AI bot কখনো সবার জন্য খোলা রাখা উচিত না।
const ADMIN_CHAT_ID = process.env.TELEGRAM_ADMIN_CHAT_ID;
if (!ADMIN_CHAT_ID) {
  console.warn('⚠️ TELEGRAM_ADMIN_CHAT_ID সেট করা নেই — নিরাপত্তার জন্য বট আপাতত কোনো মেসেজ প্রসেস করবে না। .env-এ আপনার Telegram chat id সেট করুন।');
}

function verifyWebhookSecret(headerValue) {
  if (!WEBHOOK_SECRET) return false; // secret সেট না থাকলে কোনো request-ই গ্রহণযোগ্য না
  if (!headerValue) return false;
  const a = Buffer.from(String(headerValue));
  const b = Buffer.from(WEBHOOK_SECRET);
  if (a.length !== b.length) return false;
  return crypto.timingSafeEqual(a, b);
}

// ==================== নিরাপত্তা: প্রেরকের পরিচয় (chat নয়, user) ====================
// আগে অনুমোদন হতো শুধু chat id দেখে। ADMIN_CHAT_ID যদি কোনো গ্রুপ হয় (বা ভবিষ্যতে
// গ্রুপে বসানো হয়), তাহলে সেই গ্রুপের যেকোনো সদস্য বট চালাতে পারত।
// তাই এখন chat id + অপরিবর্তনীয় Telegram user id — দুটোই মিলতে হবে।
// TELEGRAM_ADMIN_USER_IDS সেট না থাকলে বট fail-closed (কোনো কমান্ড চলবে না)।
const ADMIN_USER_IDS = new Set(
  String(process.env.TELEGRAM_ADMIN_USER_IDS || '')
    .split(',')
    .map((v) => v.trim())
    .filter(Boolean)
);
if (ADMIN_USER_IDS.size === 0) {
  console.log('ℹ️ Telegram AI assistant বন্ধ (TELEGRAM_ADMIN_USER_IDS নেই)। Approve/Reject, নোটিফিকেশন ও সাপোর্ট রিপ্লাই এতে আটকায় না।');
}

/**
 * প্রেরক অনুমোদিত কিনা — username/display name/মেসেজের টেক্সট কিছুই বিশ্বাস করা হয় না,
 * শুধু অপরিবর্তনীয় numeric id দেখা হয়। যেকোনো একটা শর্ত না মিললে false (fail closed)।
 */
function isAuthorizedSender(msg) {
  const chatId = msg && msg.chat ? msg.chat.id : null;
  const fromId = msg && msg.from ? msg.from.id : null;
  if (chatId === null || chatId === undefined) return false;
  if (fromId === null || fromId === undefined) return false;
  if (msg.from && msg.from.is_bot) return false;
  if (!ADMIN_CHAT_ID || String(chatId) !== String(ADMIN_CHAT_ID)) return false;
  if (ADMIN_USER_IDS.size === 0) return false;
  return ADMIN_USER_IDS.has(String(fromId));
}

// ==================== নিরাপত্তা: রিপ্লে সুরক্ষা ====================
// Telegram ডেলিভারি নিশ্চিত করতে একই update বারবার পাঠাতে পারে (আমাদের রেসপন্স দেরি
// হলে বা 5xx হলে)। ডিডুপ ছাড়া একই কাজ দুবার হতে পারত। update_id একবারই গ্রহণযোগ্য।
const SEEN_UPDATE_LIMIT = 1000;
const seenUpdateIds = new Set();

function isDuplicateUpdate(updateId) {
  if (updateId === null || updateId === undefined) return false;
  const key = String(updateId);
  if (seenUpdateIds.has(key)) return true;
  seenUpdateIds.add(key);
  if (seenUpdateIds.size > SEEN_UPDATE_LIMIT) {
    // সবচেয়ে পুরোনোটা বাদ (Set ইনসারশন-অর্ডার ধরে রাখে)
    seenUpdateIds.delete(seenUpdateIds.values().next().value);
  }
  return false;
}

// Anthropic response-এ text ছাড়া অন্য block-ও থাকতে পারে; content[0].text ধরে
// নিলে undefined হয়ে পরের `.includes()` throw করে, ফলে admin শুধু generic
// "সমস্যা হয়েছে" দেখত। তাই সব text block জোড়া লাগানো হচ্ছে।
function extractText(response) {
  const blocks = Array.isArray(response?.content) ? response.content : [];
  return blocks
    .filter((block) => block && block.type === 'text' && typeof block.text === 'string')
    .map((block) => block.text)
    .join('\n')
    .trim();
}

const anthropic = new Anthropic({ apiKey: ANTHROPIC_API_KEY, timeout: 60 * 1000, maxRetries: 1 });
const conversations = {};

// ==================== নিরাপত্তা: অডিট ট্রেইল ====================
// প্রতিটা privileged অপারেশন — অনুমোদিত হোক বা প্রত্যাখ্যাত — audit_logs-এ যায়।
// কখনো টোকেন/সিক্রেট/ফাইলের কনটেন্ট লেখা হয় না; শুধু পরিচয়, কমান্ড ও ফলাফল।
// লগিং ব্যর্থ হলেও বটের ফ্লো কখনো ব্লক হয় না (auditLog নিজেই throw করে না)।
function auditTelegram({ action, status = 'success', riskLevel = 'medium', details = {} }) {
  try {
    require('./services/auditLog').logEvent({
      actorType: 'system',
      actorUsername: 'TELEGRAM_BOT',
      action,
      category: 'security',
      status,
      riskLevel,
      details
    });
  } catch (e) { /* non-fatal */ }
}

const SYSTEM_PROMPT = `তুমি Bet420-র AI Assistant। Bet420 একটি অনলাইন গেমিং প্ল্যাটফর্ম Node.js/Express দিয়ে তৈরি।
তুমি বাংলায় কথা বলবে এবং Bet420-র admin Mahmud-কে সাহায্য করবে।

তুমি করতে পারবে:
- Bet420-র কোড সম্পর্কে সাহায্য করা
- Bug fix করতে সাহায্য করা
- নতুন feature এর পরামর্শ দেওয়া

তোমার কাছে কোড, সার্ভার বা ডাটাবেসের কোনো প্রবেশাধিকার নেই; কোনো ফাইল পড়তে বা বদলাতে পারো না। শুধু পরামর্শ দাও।

সবসময় বাংলায় উত্তর দাও।`;

// Telegram API helper — নোটিফিকেশন ও webhook যে বটে চলে সেই একই টোকেন
const telegramAPI = (method, data) => telegramRequest(method, data);

// Webhook set — বিস্তারিত services/telegramWebhookSetup.js
async function setWebhook() {
  const result = await registerWebhook();
  if (result.ok) console.log('🔗 Telegram Webhook set:', result.url);
  else console.warn('⚠️ Telegram webhook রেজিস্টার হয়নি:', result.description);
}

// Message handle করা
async function handleMessage(msg) {
  const chatId = msg && msg.chat ? msg.chat.id : null;
  const fromId = msg && msg.from ? msg.from.id : null;
  const userMessage = msg && typeof msg.text === 'string' ? msg.text : null;

  if (!userMessage) return;

  // নিরাপত্তা: chat id **এবং** অপরিবর্তনীয় user id — দুটোই allowlist-এ থাকতে হবে।
  // অননুমোদিত কেউ কোনো রেসপন্স পায় না — কোনো উত্তরও যায় না (probing-এ তথ্য ফাঁস হয় না)।
  if (!isAuthorizedSender(msg)) {
    console.warn(`⚠️ অননুমোদিত Telegram প্রেরক (chat=${chatId}, user=${fromId}) — উপেক্ষা করা হলো।`);
    auditTelegram({
      action: 'TELEGRAM_BOT_UNAUTHORIZED',
      status: 'failure',
      riskLevel: 'high',
      details: { chatId: chatId === null ? null : String(chatId), fromId: fromId === null ? null : String(fromId) }
    });
    return;
  }

  if (userMessage === '/start') {
    conversations[chatId] = [];
    await telegramAPI('sendMessage', {
      chat_id: chatId,
      text: '🎮 *Bet420 AI Assistant*\n\nআমি তোমার Bet420 প্ল্যাটফর্মের AI Assistant!\n\n/pending - অপেক্ষমাণ ডিপোজিট/উইথড্র\n/reply userId উত্তর - সাপোর্ট রিপ্লাই\n/clear - কথোপকথন মুছো',
      parse_mode: 'Markdown'
    });
    return;
  }

  if (userMessage === '/clear') {
    conversations[chatId] = [];
    await telegramAPI('sendMessage', { chat_id: chatId, text: '✅ কথোপকথন মুছে ফেলা হয়েছে!' });
    return;
  }

  if (!conversations[chatId]) conversations[chatId] = [];

  await telegramAPI('sendChatAction', { chat_id: chatId, action: 'typing' });

  try {
    conversations[chatId].push({ role: 'user', content: userMessage });

    if (conversations[chatId].length > 10) {
      conversations[chatId] = conversations[chatId].slice(-10);
    }

    const response = await anthropic.messages.create({
      model: AI_MODEL,
      max_tokens: 2048,
      system: SYSTEM_PROMPT,
      messages: conversations[chatId]
    });

    const assistantMessage = extractText(response);
    if (!assistantMessage) {
      conversations[chatId].pop();
      await telegramAPI('sendMessage', { chat_id: chatId, text: '❌ কোনো উত্তর পাওয়া যায়নি, আবার চেষ্টা করো।' });
      return;
    }
    conversations[chatId].push({ role: 'assistant', content: assistantMessage });

    // প্লেইন টেক্সটে, টুকরো করে — AI-র অসম্পূর্ণ Markdown বা 4096+ অক্ষরে Telegram পুরো মেসেজ প্রত্যাখ্যান করত
    await sendPlainText(chatId, assistantMessage);

  } catch (error) {
    console.error('Error:', error);
    await telegramAPI('sendMessage', {
      chat_id: chatId,
      text: '❌ সমস্যা হয়েছে, আবার চেষ্টা করো।'
    });
  }
}

// টেস্টে বা webhook secret ছাড়া বুট করলে Telegram-এ কোনো নেটওয়ার্ক কল যাবে না।
// সামনে Rust থাকলে সে বসায় (server-rs/src/bot.rs)
if (process.env.NODE_ENV !== 'test' && process.env.LIVO_SOCKET !== '1') setWebhook();

module.exports = {
  handleMessage,
  verifyWebhookSecret,
  isAuthorizedSender,
  isDuplicateUpdate,
  extractText
};
