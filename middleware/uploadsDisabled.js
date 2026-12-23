// middleware/uploadsDisabled.js
// এই সাইটে ফাইল (ছবি/ভিডিও/ডকুমেন্ট) জমা রাখা হয় না। যেসব ঠিকানায় আগে ফাইল পাঠানো যেত সেগুলো এখন
// পরিষ্কার বার্তাসহ 503 দেয় — ফাইল পড়া বা জমা হয় না, আর লেখা চ্যাট/ফর্ম আগের মতোই চলে।
function uploadsDisabled(req, res) {
  return res.status(503).json({ error: req.t('uploads_disabled'), code: 'UPLOADS_DISABLED' });
}

module.exports = { uploadsDisabled };
