// services/betEffects.js
// একক বাজি বসার (COMMIT) পরের কাজ। Node-এর রুট (routes/matches.js) আর সামনের Rust সার্ভার (middleware/gatewayBans.js) দুটোই এটাই ডাকে।
const { broadcastDemoStats } = require('./socket');
const { emitMyBetsChanged } = require('./notify');

/**
 * গৌণ হিসাব (দৈনিক টার্নওভার, কমিশন, ক্যাশব্যাক, VIP, মিশন, পয়েন্ট, ব্যাজ) কিউতে — প্রতিটি ধাপ
 * ঠিক একবার (services/queueHandlers.js sports_bet_effects, ref = bet:<id>)। কিউ worker চালু না থাকলে
 * (যেমন PROCESS_ROLE=web) এখনই ইনলাইনে চলে; ব্যর্থ হলে কিউতে যায়। ref একই, তাই দুবার নয়।
 */
function sportsBetPlaced({ betId, userId, risk }) {
  emitMyBetsChanged(userId, 'placed');
  broadcastDemoStats().catch(e => console.error('demo stats:', e.message));
  const queue = require('./queue');
  const effects = { betId, userId, risk };
  (async () => {
    if (await queue.hasLiveQueueWorker() && await queue.enqueue('sports_bet_effects', effects)) return;
    try {
      await require('./queueHandlers').runSportsBetEffects(effects);
    } catch (e) {
      // বাকি ধাপ কিউতে — once() আগে সফল ধাপ আর চালাবে না
      console.error('sports bet effects (inline):', e.message);
      await queue.enqueue('sports_bet_effects', effects);
    }
  })().catch(e => console.error('sports bet effects:', e.message));
}

module.exports = { sportsBetPlaced };
