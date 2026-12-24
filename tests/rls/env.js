// RLS চালু রেখে টেস্টের ঠিকানা ও নাম। DATABASE_URL-এ মালিকের (টেস্ট) ঠিকানা থাকে; সীমিতটা এখান থেকে তৈরি হয়।
const path = require('path');
const { TABLES } = require('../../services/rowSecurity');

// একবারই পড়া হয় (setup.js মালিকের ঠিকানা রেখে দেয়), যাতে টেস্ট DATABASE_URL মুছলে সেটা আবার ফিরে না আসে
if (!process.env.RLS_TEST_OWNER_URL) require('dotenv').config({ path: path.join(__dirname, '..', '..', '.env.test'), quiet: true });
const OWNER = process.env.RLS_TEST_OWNER_URL || process.env.DATABASE_URL || 'postgres://postgres:postgres@localhost:5432/bet420_test';
const db = new URL(OWNER).pathname.slice(1);
// role পুরো PostgreSQL সার্ভারে এক, তাই ডাটাবেসের নাম জুড়ে দেওয়া: পাশাপাশি চলা রান একে অন্যেরটা ছোঁয় না
const ROLE = `livo_rls_${db.replace(/\W/g, '_')}`.slice(0, 50);
const PASSWORD = 'RowSecurityTestOnly0123456789ABCDEF';

module.exports = {
  ROLE, PASSWORD, ALL_TABLES: Object.keys(TABLES).join(','),
  ownerUrl: () => OWNER,
  limitedUrl: () => { const u = new URL(OWNER); u.username = ROLE; u.password = PASSWORD; return u.toString(); }
};
