// KYC পাতা ও উইথড্রর KYC-গেট শুধু সেটিং চালু থাকলে কাজ করে (ডিফল্ট বন্ধ)। যে suite সেগুলো পরীক্ষা করে সেটা এটা ডাকে।
const { pool } = require('../../db');

const setKycRequired = (on) => pool.query(
  "INSERT INTO site_settings (key, value) VALUES ('kyc_required_for_withdrawal', $1) ON CONFLICT (key) DO UPDATE SET value = $1", [on ? '1' : '0']);

function useKycRequired() {
  beforeAll(() => setKycRequired(true));
  afterAll(() => setKycRequired(false));
}

module.exports = { setKycRequired, useKycRequired };
