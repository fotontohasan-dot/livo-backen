// services/freebetAlert.js
// ---------------------------------------------------------------------------
// প্রথম-ডিপোজিট ফ্রি বেট দিতে ব্যর্থ হলে (services/freebet.js-এর SAVEPOINT catch) শুধু গণনা + অ্যালার্ট।
// টাকার লজিকে কিছু নেই: ডিপোজিট অনুমোদন আগের মতোই চলে, এখানে শুধু "নীরবে বাদ পড়া" দৃশ্যমান করা হয়।
//   - process-মেমরি কাউন্টার + বিদ্যমান Prometheus কাউন্টার (bet420_freebet_grant_failures_total)
//   - বিদ্যমান অ্যাডমিন টেলিগ্রাম পথ (services/telegramNotify, category 'system'), সর্বোচ্চ ঘণ্টায় ১টি (প্রতি প্রসেসে)
//   - মেসেজে শুধু সংখ্যা: ইউজার-আইডি ও গণনা; কোনো সিক্রেট/এরর-বার্তা/ঠিকানা নয়
// কখনো throw করে না এবং ডিপোজিটের transaction আটকায় না (টেলিগ্রাম কল await করা হয় না)।
// ---------------------------------------------------------------------------

const ALERT_INTERVAL_MS = 60 * 60 * 1000; // ১ ঘণ্টা

const state = { total: 0, sinceLastAlert: 0, lastAlertAt: 0 };

function buildMessage(userId, sinceLastAlert) {
  const uid = Number.isFinite(Number(userId)) ? Number(userId) : 'অজানা';
  return `⚠️ <b>ফ্রি বেট দিতে ব্যর্থ</b>\nডিপোজিট অনুমোদন হয়েছে, কিন্তু প্রথম-ডিপোজিট ফ্রি বেট দেওয়া যায়নি।\nইউজার আইডি: ${uid}\nএই ঘণ্টায় মোট ব্যর্থতা: ${sinceLastAlert}\nসার্ভার লগে "grantFirstDepositFreeBet" দেখুন।`;
}

/**
 * @param {number|string} userId
 * @param {Object} [opts] - টেস্টের জন্য: { now, notify }
 * @returns {{counted: boolean, alerted: boolean}}
 */
function recordFreeBetGrantFailure(userId, opts = {}) {
  let alerted = false;
  try {
    state.total += 1;
    state.sinceLastAlert += 1;
    try { require('./metrics').incFreeBetGrantFailure(); } catch (_) { /* মেট্রিক ঐচ্ছিক */ }

    const now = typeof opts.now === 'number' ? opts.now : Date.now();
    if (state.lastAlertAt === 0 || now - state.lastAlertAt >= ALERT_INTERVAL_MS) {
      const count = state.sinceLastAlert;
      state.lastAlertAt = now;
      state.sinceLastAlert = 0;
      alerted = true;
      const notify = opts.notify || require('./telegramNotify').notifyTelegram;
      // await নয়: ডিপোজিটের transaction-এর ভেতর নেটওয়ার্ক অপেক্ষা নেই
      Promise.resolve()
        .then(() => notify(buildMessage(userId, count), { category: 'system', disablePreview: true }))
        .catch(() => { /* অ্যালার্ট ব্যর্থ হলেও মূল পথ অক্ষুণ্ণ */ });
    }
  } catch (_) { /* কখনো throw নয় */ }
  return { counted: true, alerted };
}

function getFreeBetFailureCount() { return state.total; }
function _resetForTest() { state.total = 0; state.sinceLastAlert = 0; state.lastAlertAt = 0; }

module.exports = { recordFreeBetGrantFailure, getFreeBetFailureCount, ALERT_INTERVAL_MS, _resetForTest };
