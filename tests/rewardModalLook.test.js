// মোডালের নতুন চেহারা: মুকুট, কাউন্টডাউন লেবেল, শতাংশ-বার, ক্লেইম বাটনের অবস্থা
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const modalSrc = fs.readFileSync(path.join(root, 'public/js/reward-modal.js'), 'utf8');
const cssSrc = fs.readFileSync(path.join(root, 'public/css/reward-modal.css'), 'utf8');

function env() {
  const dom = new JSDOM('<!doctype html><html lang="bn"><body></body></html>', { runScripts: 'outside-only', pretendToBeVisual: true });
  const w = dom.window;
  w.setInterval = () => 1; w.clearInterval = () => {};
  w.requestAnimationFrame = (cb) => { cb(0); return 1; };
  w.eval(modalSrc);
  return w;
}

describe('RewardModal look', () => {
  test('মুকুট SVG ও রিবন আছে, বন্ধ (X) বাটন আছে', () => {
    const w = env(); w.RewardModal.open({ title: 'পুরস্কার' });
    const d = w.document;
    expect(d.querySelector(".rm-head")).not.toBeNull();
    expect(d.querySelector('.rm-ribbon').textContent).toBe('পুরস্কার');
    expect(d.querySelector('.rm-close')).not.toBeNull();
  });

  test('কাউন্টডাউনে "অবশিষ্ট সময়" লেবেল, তিনটি বক্স অপরিবর্তিত', () => {
    const w = env(); w.RewardModal.open({ title: 't', countdownSeconds: 3600 });
    const c = w.document.querySelector('.rm-count');
    expect(c.getAttribute('data-label')).toBe('অবশিষ্ট সময়');
    expect(c.querySelectorAll('span').length).toBe(3);
  });

  test('প্রগ্রেস বারের ভেতরে সার্ভারের সংখ্যা থেকে শতাংশ (২ দশমিক)', () => {
    const w = env(); w.RewardModal.open({ title: 't' });
    w.RewardModal.setProgress({ current: 0, total: 500 });
    expect(w.document.querySelector('.rm-bar-pct').textContent).toBe('0.00%');
    w.RewardModal.setProgress({ current: 125, total: 500 });
    expect(w.document.querySelector('.rm-bar-pct').textContent).toBe('25.00%');
  });

  test('ধূসর ক্লেইম বাটনে API ডাকে না; CSS-এ disabled স্টাইল আছে', () => {
    const w = env(); let n = 0;
    w.RewardModal.open({ title: 't', onClaim: () => { n++; } });
    w.document.querySelector('.rm-claim').click();
    expect(n).toBe(0);
    expect(cssSrc).toMatch(/\.rm-claim\[disabled\]\{background:#6b6b6b/);
  });

  test('আর্টওয়ার্ক ফাইলগুলো সত্যিই আছে (JS/CSS/EJS-এ উল্লেখ করা প্রতিটি /img/rewards/*.webp)', () => {
    const srcs = ['public/js/reward-flows.js', 'public/js/reward-modal.js', 'views/profile/rewards.ejs', 'views/partials/reward-fab.ejs']
      .map((f) => fs.readFileSync(path.join(root, f), 'utf8')).join('\n');
    const names = new Set((srcs.match(/\/img\/rewards\/[a-z-]+\.webp/g) || []));
    // ইউজারের PNG: egg-skin (মোডাল স্কিন), egg-card (কার্ড আইকন), packet-hero (লাল খাম)
    ['egg-skin', 'egg-card', 'packet-hero', 'wheel', 'star'].forEach((n) => {
      expect(srcs).toMatch(new RegExp("img\\('" + n + "'|/img/rewards/" + n + "\\.webp|-skin' \\+ art"));
      names.add('/img/rewards/' + n + '.webp');
    });
    names.add('/img/rewards/header.webp');
    names.forEach((n) => expect(fs.existsSync(path.join(root, 'public', n))).toBe(true));
  });

  test('হেডার ছবি লোড ব্যর্থ হলে লেখার রিবনে ফিরে যায় (fallback)', () => {
    const w = env(); w.RewardModal.open({ title: 'পুরস্কার' });
    const card = w.document.querySelector('.rm-card');
    expect(card.classList.contains('rm-noimg')).toBe(false);
    w.document.querySelector('.rm-head').dispatchEvent(new w.Event('error'));
    expect(card.classList.contains('rm-noimg')).toBe(true);
    expect(cssSrc).toMatch(/\.rm-card\.rm-noimg \.rm-head\{display:none\}/);
  });

  test('কার্ডের ছবির fallback ইনলাইন onerror ছাড়া (CSP): data-fb + কেন্দ্রীয় লিসেনার', () => {
    const ejs = ['views/profile/rewards.ejs', 'views/partials/reward-fab.ejs', 'views/promotions.ejs']
      .map((f) => fs.readFileSync(path.join(root, f), 'utf8')).join('\n');
    const flows = fs.readFileSync(path.join(root, 'public/js/reward-flows.js'), 'utf8');
    expect(ejs).not.toMatch(/onerror\s*=/);
    const dom = new JSDOM('<!doctype html><body><span class="rf-ico"><img data-fb="X" src="/nope.webp"></span></body>', { runScripts: 'outside-only' });
    const w = dom.window;
    w.RewardModal = { open() {}, setLabels() {} };
    try { w.eval(flows); } catch (e) { /* বাকি অংশ DOM-নির্ভর হলে উপেক্ষা; লিসেনার আগেই বসে */ }
    w.document.querySelector('img').dispatchEvent(new w.Event('error'));
    expect(w.document.querySelector('.rf-ico').textContent).toBe('X');
    expect(w.document.querySelector('img')).toBeNull();
  });
});
