// routes/media.js
// পুরনো /media/<key> লিংক: ফাইল আর রাখা হয় না, তাই সবার জন্য একই খালি 404।
const express = require('express');

const router = express.Router();
router.use((req, res) => res.status(404).set('Cache-Control', 'no-store').end());

module.exports = router;
