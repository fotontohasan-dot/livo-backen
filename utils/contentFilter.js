// utils/contentFilter.js
// চ্যাটের গালি, অশ্লীল/১৮+ শব্দ ও লিংক ধরা। হিসাব Rust-এ: native/src/content.rs
// শব্দ যোগ/বাদ: native/data/content_filter.json বদলে `npm run build:rust`।
//
// প্রতিটা ফাংশনের ফল: { flagged, reason, matched }
const { call } = require('./rustCore');

const { BANGLA_BAD_WORDS, ENGLISH_BAD_WORDS, ADULT_KEYWORDS, ADULT_DOMAINS } = call('content_constants');

const check = (mode) => (text) => call('content_check', { mode, text: typeof text === 'string' ? text : '' });

module.exports = {
  containsBadContent: check('content'), // গালি, অশ্লীল শব্দ, ১৮+ প্যাটার্ন
  containsBadLink: check('link'), // যেকোনো লিংক (চ্যাটে কোনো লিংকই চলে না)
  checkContent: check('all'),
  BANGLA_BAD_WORDS, ENGLISH_BAD_WORDS, ADULT_KEYWORDS, ADULT_DOMAINS
};
