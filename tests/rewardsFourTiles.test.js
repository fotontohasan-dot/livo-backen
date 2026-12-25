// আমার পুরস্কার: চারটা ঘর; প্রতিটা পুরস্কার ঠিক একটা ঘরে, ঘরের সংখ্যাগুলোর যোগফল = মোট ক্লেমযোগ্য
const fs = require('fs');
const path = require('path');
const { getCsrfAgent, uniqueUsername, uniquePhone } = require('./helpers/app');
const { pool } = require('../db');
const { getRewardBadges } = require('../services/rewardBadges');

describe('আমার পুরস্কার — চারটা ঘর', () => {
  let html; let id;
  beforeAll(async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const username = uniqueUsername();
    await agent.post('/register').type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
    await pool.query(`INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1, 50, 'tiles', 'active')`, [id]);
    html = (await agent.get('/profile/rewards')).text;
  });
  const section = (k) => html.slice(html.indexOf(`id="rw-${k}"`), html.indexOf('</section>', html.indexOf(`id="rw-${k}"`)));

  test('প্রতিটা সারি নিজের ঘরে, একবারই', () => {
    const want = {
      claim: ['data-reward-modal="wheel"', 'data-reward-modal="egg"', 'data-reward-modal="red"', 'data-rm2="dep-welcome"', 'data-rm2="dep-daily"', 'data-rm2="dep-friday"', 'data-rm2="freebet"', 'data-rm2="missions"'],
      cash: ['data-rm2="cashback"', 'data-rm2="weekly"', 'data-rm2="monthly"'],
      turn: ['class="rw-tier rw-hl"', 'data-reward-modal="vip"', 'class="card rw-tiers"'],
      more: ['data-pm="referral"', 'data-rm2="contest"', 'data-rm2="tournaments"', 'data-pm="streak"', 'data-reward-modal="achievements"']
    };
    Object.keys(want).forEach((k) => want[k].forEach((x) => {
      expect([k, x, section(k).includes(x)]).toEqual([k, x, true]);
      expect([x, html.split(x).length - 1]).toEqual([x, 1]);
    }));
  });

  test('ঘর ও VIP কার্ডের সংখ্যা মিলিয়ে সব ক্লেমযোগ্য পুরস্কার একবার করে গোনা', async () => {
    const keys = [...html.matchAll(/data-reward-sum="([^"]+)"/g)].flatMap((m) => m[1].split(','));
    expect(keys.slice().sort()).toEqual(Object.keys((await getRewardBadges(id)).items).sort());
    expect(html).toMatch(/data-reward-sum="luckyWheel,[^"]*">1<\/span>/);
  });

  test('ইংরেজি পপ-আপের নিজস্ব ছবি আছে', () => {
    ['header-en', 'egg-skin-en', 'tile-claim', 'tile-cash', 'tile-turn', 'tile-more'].forEach((n) =>
      expect(fs.existsSync(path.join(__dirname, '..', `public/img/rewards/${n}.webp`))).toBe(true));
  });
});
