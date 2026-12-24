const express = require('express');
const { requireIntParam } = require('../middleware/validate');
const router = express.Router();
const { requireFeature } = require('../middleware/featureGate');

// পুরো রাউটারে ফিচার গেট — নির্দিষ্ট রুট নয়, রাউটার-লেভেলে বসানো হয়েছে
// যাতে ভবিষ্যতে যোগ হওয়া সাব-রুটও আপনাআপনি সুরক্ষিত থাকে, আর সরাসরি
// URL দিয়ে কোনো পথ বাদ পড়ে না যায়।
router.use(requireFeature('news'));

const { pool } = require('../db');
const { publicName } = require('../utils/publicName');
const withAuthor = (n) => ({ ...n, author: n.author ? publicName(n.author) : '' });

router.get('/', async (req, res) => {
  try {
    const { sport } = req.query;
    let query = `SELECT n.id, n.title, n.content, n.image_url, n.sport, n.views, n.created_at, u.username as author FROM news n LEFT JOIN users u ON n.author_id=u.id`;
    const params = [];
    if (sport) { params.push(sport); query += ` WHERE n.sport=$1`; }
    query += ` ORDER BY n.created_at DESC`;
    const news = await pool.query(query, params);
    res.render('news', { news: news.rows.map(withAuthor), sport });
  } catch (err) {
    res.render('news', { news: [], sport: null });
  }
});

// ত্রুটিপূর্ণ id (abc, 1e309, ইত্যাদি) আগে সরাসরি PostgreSQL-এ পৌঁছে 22P02/22003 এরর
// ঘটাত, তারপর catch ব্লক ধরে রিডাইরেক্ট করত। ইউজার নিরাপদ উত্তরই পেত, কিন্তু প্রতিটা
// এমন রিকোয়েস্টে অপ্রয়োজনীয় DB রাউন্ড-ট্রিপ হতো। এখন রুটে ঢোকার আগেই যাচাই হয়;
// গন্তব্য আগের catch ব্লকের মতোই।
router.get('/:id', requireIntParam('id', '/news'), async (req, res) => {
  try {
    await pool.query(`UPDATE news SET views=views+1 WHERE id=$1`, [req.params.id]);
    const article = await pool.query(`SELECT n.id, n.title, n.content, n.image_url, n.sport, n.views, n.created_at, u.username as author FROM news n LEFT JOIN users u ON n.author_id=u.id WHERE n.id=$1`, [req.params.id]);
    if (!article.rows[0]) return res.redirect('/news');
    const related = await pool.query(`SELECT id, title, created_at FROM news WHERE sport=$1 AND id!=$2 ORDER BY created_at DESC LIMIT 3`, [article.rows[0].sport, req.params.id]);
    res.render('news-detail', { article: withAuthor(article.rows[0]), related: related.rows });
  } catch (err) {
    res.redirect('/news');
  }
});

module.exports = router;
