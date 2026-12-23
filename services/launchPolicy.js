// services/launchPolicy.js
// গেম খোলার সময় প্রক্সি/Tor আটকানো হবে কি না। বদলানোর পথ POST /admin/settings/game-launch (settings_edit + 2FA + অডিট)।
// সেটিং না থাকলে GAME_LAUNCH_BLOCK_VPN env (ডিফল্ট: আটকায় না)।
const { getSetting } = require('./settings');

const KEY = 'block_proxy_on_game_launch';

async function blocksProxy() {
  const v = await getSetting(KEY);
  if (v === '1') return true;
  if (v === '0') return false;
  return process.env.GAME_LAUNCH_BLOCK_VPN === 'true';
}

module.exports = { KEY, blocksProxy };
