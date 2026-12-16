// রিওয়ার্ড পেজ লেআউট (ধাপ খ): শুধু UI — ডেটা/ক্লেইম রুট অপরিবর্তিত। ডিবি ছাড়াই চলে (EJS সরাসরি রেন্ডার)।
const fs = require('fs');
const path = require('path');
const ejs = require('ejs');

const root = path.join(__dirname, '..');
const loc = (l) => JSON.parse(fs.readFileSync(path.join(root, 'locales', l + '.json'), 'utf8'));
const css = fs.readFileSync(path.join(root, 'public/css/reward-modal.css'), 'utf8');
const tiers = [{ min_turnover: 5000, bonus_amount: 50 }, { min_turnover: 10000, bonus_amount: 100 }];

function render(lang, { currentTier = null, badgesTotal = 2 } = {}) {
  const dict = loc(lang);
  const t = new Proxy(function (k) { return dict[k] !== undefined ? dict[k] : k; }, {
    get: (o, k) => (typeof k === 'string' ? (dict[k] !== undefined ? dict[k] : k) : undefined)
  });
  const base = {
    t, user: { id: 1, username: 'u' }, cspNonce: 'x', csrfToken: 'c', lang, assetVersion: 'd',
    jsonScriptSafe: JSON.stringify, currentPath: '/profile/rewards',
    badgesPreview: { totalCount: 0, earnedCount: 0, earned: [] },
    referralSummary: { totalInvites: 2, totalCommission: 10 },
    rewardBadges: { total: badgesTotal, items: { luckyWheel: badgesTotal ? 1 : 0 } },
    reward: { turnover: 1200, tiers, currentTier, nextTier: tiers[0], claimed: false, claimedAmount: 0 }
  };
  const extra = {};
  for (let i = 0; i < 80; i++) {
    let err = null; let out = '';
    ejs.renderFile(path.join(root, 'views/profile/rewards.ejs'), { ...base, ...extra, locals: { ...base, ...extra } },
      { views: [path.join(root, 'views')] }, (e, h) => { err = e; out = h; });
    if (!err) return out;
    const m = /(\w+) is not defined/.exec(err.message);
    if (!m) throw err;
    extra[m[1]] = '';
  }
  throw new Error('render stubs exhausted');
}

describe.each(['en', 'bn'])('রিওয়ার্ড পেজ (%s)', (lang) => {
  const dict = loc(lang);

  test('টিয়ার না থাকলে বার্তা টার্নওভার কার্ডের ভেতরে (একবার), আলাদা বোনাস কার্ড নেই', () => {
    const h = render(lang);
    const tier = h.slice(h.indexOf('class="rw-tier'), h.indexOf('</a>', h.indexOf('class="rw-tier')));
    expect(tier).toContain('rw-tier-hint');
    expect(tier).toContain(dict.bet_more_for_reward);
    expect(h.split(dict.bet_more_for_reward).length - 1).toBe(1);
    expect(h).not.toContain(dict.your_current_bonus);
    expect(h).not.toContain(dict.min_tier_label);
  });

  test('টিয়ার থাকলে বোনাস কার্ড ও আগের ক্লেইম ফর্ম, হিন্ট নেই', () => {
    const h = render(lang, { currentTier: tiers[0] });
    expect(h).not.toContain('rw-tier-hint');
    expect(h).toContain(dict.your_current_bonus);
    expect(h).toContain('action="/profile/rewards/claim"');
  });

  test('মিশন সারিতে কাঁচা কী নেই; id অপরিবর্তিত; ক্লেইম-সেন্টার বোতাম সরানো (মালিকের সিদ্ধান্ত)', () => {
    const h = render(lang);
    expect(h).not.toContain('menu_missions');
    expect(h).toContain(dict.menu_missions);
    expect(h).not.toContain('href="/profile/claim-center"');
    ['turnoverProgressFill', 'turnoverProgressPct', 'goldenEggCard'].forEach((id) => expect(h).toContain('id="' + id + '"'));
  });

  test('ক্রম: লাকি হুইল, সোনার ডিম, লাল খাম সবার আগে; ক্লেইম-সেন্টার পিল নেই', () => {
    const h = render(lang, { badgesTotal: 3 });
    expect(h).not.toContain('rw-cc');
    expect(h).not.toContain('data-rw="claimCenter"');
    const at = (k) => h.indexOf(k);
    const wheel = at('data-reward-modal="wheel"'); const egg = at('data-reward-modal="egg"'); const red = at('data-reward-modal="red"');
    expect(wheel).toBeGreaterThan(-1);
    expect(wheel).toBeLessThan(egg);
    expect(egg).toBeLessThan(red);
    ['class="rw-tier', 'data-rm2="freebet"', 'data-rm2="cashback"', 'class="rw-ach', 'data-rm2="tournaments"'].forEach((k) => expect(at(k)).toBeGreaterThan(red));
  });

  test('সাপ্তাহিক/মাসিক সারির শিরোনাম আলাদা; আইকন ডুপ্লিকেট নেই', () => {
    const h = render(lang);
    expect(dict.per_weekly_cashback).not.toBe(dict.rm_mo_title);
    expect(h).not.toContain(dict.per_title);
    expect(h).toContain('📈');
    expect(h).toContain('🏟️');
    expect(h.split('🏆').length - 1).toBe(1); // শুধু টার্নওভার কার্ডে
  });

  test('সব ডান-পিল একই নিয়মে: rw-go, ক্লেইমযোগ্য না হলে ধূসর তীর', () => {
    const h = render(lang, { badgesTotal: 0 });
    expect(h).not.toMatch(/class="[^"]*\bdz75-(46|13)\b/);
    expect(h).toContain('rw-go rw-gray');
    expect(h).not.toContain('rw-go rw-claim');
  });
});

test('menu_missions দুই ভাষাতেই আছে', () => {
  expect(loc('en').menu_missions).toBe('Missions');
  expect(loc('bn').menu_missions).toBe('মিশন');
});

test('CSS: পিল ≥৪৪px, রিডিউসড-মোশন মানে, মোডালের (z-index 10000) নিচে', () => {
  expect(css).toMatch(/\.rw-cc\{[^}]*min-height:44px/);
  expect(css).toMatch(/\.rw-page \.rw-go\{[^}]*min-height:44px/);
  expect(css).toMatch(/prefers-reduced-motion:reduce\)\{\.rw-cc/);
  const z = /\.rw-cc-wrap\{[^}]*z-index:(\d+)/.exec(css);
  expect(Number(z[1])).toBeLessThan(30); // .rm-fab z-index 30
});
