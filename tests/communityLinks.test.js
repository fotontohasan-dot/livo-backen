// টেলিগ্রাম চ্যানেল ও ফেসবুক গ্রুপ লিংক — হেল্প সেন্টার, সাপোর্ট পপআপ ও প্রোফাইল টাইল
const path = require('path');
const fs = require('fs');
const ejs = require('ejs');
const { getCommunityLinks, DEFAULT_TELEGRAM_URL, DEFAULT_FACEBOOK_URL } = require('../utils/communityLinks');

const bn = JSON.parse(fs.readFileSync(path.join(__dirname, '..', 'locales/bn.json'), 'utf8'));
const t = Object.assign((k) => bn[k] || k, bn);
const view = (p) => path.join(__dirname, '..', 'views', p);

describe('communityLinks', () => {
  test('ডিফল্ট লিংক', () => {
    expect(getCommunityLinks({})).toEqual({ telegram: DEFAULT_TELEGRAM_URL, facebook: DEFAULT_FACEBOOK_URL });
    expect(DEFAULT_TELEGRAM_URL).toBe('https://t.me/bet420net');
  });

  test('env দিয়ে বদলানো যায়, অ-https মান বাদ', () => {
    const l = getCommunityLinks({ COMMUNITY_TELEGRAM_URL: 'https://t.me/x', COMMUNITY_FACEBOOK_URL: 'javascript:alert(1)' });
    expect(l).toEqual({ telegram: 'https://t.me/x', facebook: '' });
  });

  test('হেল্প সেন্টার পেজে দুই বাটন নতুন ট্যাবে খোলে', async () => {
    const html = await ejs.renderFile(view('help-center.ejs'), { t, cspNonce: 'n', communityLinks: getCommunityLinks({}) });
    expect(html).toContain(`href="${DEFAULT_TELEGRAM_URL}"`);
    expect(html).toContain(`href="${DEFAULT_FACEBOOK_URL}"`);
    expect(html).toContain('fa-telegram-plane');
    expect(html).toContain('target="_blank" rel="noopener noreferrer"');
  });

  test('সাপোর্ট পপআপে দুই বাটন; লিংক খালি হলে বাটন লুকানো', async () => {
    const html = await ejs.renderFile(view('profile/modals/support.ejs'), { t, communityLinks: getCommunityLinks({}) });
    expect(html).toContain(`href="${DEFAULT_TELEGRAM_URL}"`);
    expect(html).toContain(`href="${DEFAULT_FACEBOOK_URL}"`);
    const empty = await ejs.renderFile(view('profile/modals/support.ejs'), { t, communityLinks: { telegram: '', facebook: '' } });
    expect(empty).not.toContain('pm-ico-telegram');
    expect(empty).not.toContain(bn.community_title);
  });

  test('প্রোফাইল টাইলে দুই লিংক আছে', () => {
    const idx = fs.readFileSync(view('profile/index.ejs'), 'utf8');
    expect(idx).toContain('mc-tile-icon-telegram');
    expect(idx).toContain('mc-tile-icon-facebook');
  });
});
