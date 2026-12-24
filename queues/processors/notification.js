// queues/processors/notification.js
const { pool } = require('../../db');
const { runForUser } = require('../../services/dbContext');
const { sendPushToAdmins } = require('../../services/push');
const { notifyTelegram } = require('../../services/telegramNotify');

async function processNotificationJob(job) {
  const { data, name } = job;

  // ইন-অ্যাপ নোটিফিকেশন (notifications টেবিল) + Telegram — নির্দিষ্ট userIds টার্গেট করা হলে
  if (Array.isArray(data.userIds) && data.userIds.length) {
    for (const uid of data.userIds) {
      // Redis না থাকলে কাজটা অনুরোধের ভেতরেই চলে (queues/producers.js), তাই সারিটা প্রাপকের হয়ে লেখা হয়
      await runForUser(uid, () => pool.query(
        `INSERT INTO notifications (user_id, title, message, type) VALUES ($1, $2, $3, 'info')`,
        [uid, data.title, data.message]
      ));
    }
    if (data.telegramText) await notifyTelegram(data.telegramText, { category: data.telegramCategory });
  }

  // ব্রাউজার/মোবাইল Web Push — সব সাবস্ক্রাইবড অ্যাডমিনকে
  await sendPushToAdmins(name, data.title, data.message);
}

module.exports = { processNotificationJob };
