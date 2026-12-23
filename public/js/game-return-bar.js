// public/js/game-return-bar.js
// ট্রান্সফার-ওয়ালেট গেমে টাকা রয়ে গেলে নিচে ছোট বার: কত টাকা, কেন অপেক্ষা, আর "এখনই ফেরত আনুন" বোতাম।
// db-live-launcher.js ও db-gaming-return.js ব্যবহার করে (CSP-safe, inline script নেই)।
(function () {
  'use strict';
  function lang() { return (document.documentElement.getAttribute('lang') || 'en').slice(0, 2); }
  function t(en, bn) { return lang() === 'bn' ? bn : en; }
  var bars = {};

  function hide(key) {
    if (bars[key] && bars[key].parentNode) bars[key].parentNode.removeChild(bars[key]);
    delete bars[key];
  }

  /** out: { state, balance, last } — services/gameBalanceReturn.js-এর উত্তর; onReturn: বোতামের কাজ */
  function show(key, out, onReturn) {
    var state = out.state === 'rate_limited' || out.state === 'busy' ? out.last : out.state;
    var money = Number(out.balance) || 0;
    var text = null;
    if (state === 'transfer_pending') text = t('Your game balance is on its way back. This can take a few minutes.', 'গেমের টাকা ফেরত আসছে, কয়েক মিনিট লাগতে পারে।');
    else if (money > 0 && state === 'open_bets') text = t('৳{v} is still in the game. It returns after your open bets settle.', 'গেমে ৳{v} আছে। চলমান বাজি শেষ হলে ফিরবে।');
    else if (money > 0 && (state === 'watching' || state === 'failed')) text = t('৳{v} is still in the game. It returns by itself in a few minutes.', 'গেমে ৳{v} আছে। কয়েক মিনিটের মধ্যে নিজে থেকেই ফিরবে।');
    hide(key);
    if (!text) return;

    var bar = document.createElement('div');
    bar.setAttribute('role', 'status');
    bar.setAttribute('data-game-return', key);
    var s = bar.style;
    s.position = 'fixed'; s.left = '12px'; s.right = '12px'; s.bottom = '76px'; s.zIndex = '9990'; s.display = 'flex'; s.alignItems = 'center'; s.gap = '10px';
    s.padding = '10px 14px'; s.borderRadius = '12px'; s.background = '#1e293b'; s.color = '#fff'; s.fontSize = '14px'; s.boxShadow = '0 6px 24px rgba(0,0,0,.35)';
    var label = document.createElement('span');
    label.style.flex = '1';
    label.textContent = text.replace('{v}', money.toLocaleString(lang() === 'bn' ? 'bn-BD' : 'en-US'));
    bar.appendChild(label);
    if (state !== 'transfer_pending') {
      var b = document.createElement('button');
      b.type = 'button';
      b.textContent = t('Return now', 'এখনই ফেরত আনুন');
      b.style.cssText = 'min-height:44px;padding:8px 14px;border:0;border-radius:10px;background:#f5c518;color:#111;font-weight:700';
      b.addEventListener('click', function () { b.disabled = true; onReturn(); });
      bar.appendChild(b);
    }
    document.body.appendChild(bar);
    bars[key] = bar;
  }

  window.GameReturnBar = { show: show, hide: hide };
})();
