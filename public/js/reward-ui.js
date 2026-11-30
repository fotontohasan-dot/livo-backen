/* Reward UI extras (design only): carousel arrows between egg / red packet / wheel, winners ticker,
   deposit-required button. Reads nothing new from the server and writes nothing; it only clicks the
   existing [data-reward-modal] openers and links to the existing deposit page. */
(function (w, d) {
  'use strict';
  var RM = w.RewardModal; if (!RM) return;
  var L = {}; var cfg = d.getElementById('rm-labels');
  if (cfg) { try { L = JSON.parse(cfg.textContent) || {}; } catch (e) { L = {}; } }
  var ORDER = [
    { key: 'egg', label: 'rm_egg_title', img: '/img/rewards/pot.webp' },
    { key: 'red', label: 'rm_red_title', img: '/img/rewards/packet.webp' },
    { key: 'wheel', label: 'rm_wheel_title', img: '/img/rewards/wheel.webp' }
  ];
  function esc(s) { var e = d.createElement('div'); e.textContent = s == null ? '' : String(s); return e.innerHTML; }
  function open(key) {
    var b = d.createElement('button'); b.type = 'button'; b.setAttribute('data-reward-modal', key); b.hidden = true;
    d.body.appendChild(b); b.click(); d.body.removeChild(b);
  }
  function currentIndex(card) {
    var t = (card.querySelector('.rm-ribbon') || {}).textContent || '';
    for (var i = 0; i < ORDER.length; i++) if (L[ORDER[i].label] && t.trim() === String(L[ORDER[i].label]).trim()) return i;
    return -1;
  }
  function addNav(card) {
    if (card.querySelector('.rmu-nav')) return;
    var i = currentIndex(card); if (i < 0) return;
    var n = ORDER.length, prev = ORDER[(i + n - 1) % n], next = ORDER[(i + 1) % n];
    var nav = d.createElement('div'); nav.className = 'rmu-nav';
    nav.innerHTML = '<button type="button" class="rmu-arrow rmu-prev" aria-label="prev"></button>' +
      ORDER.map(function (o, k) { return '<span class="rmu-ico' + (k === i ? ' rmu-on' : '') + '"><img src="' + o.img + '" alt="" draggable="false"></span>'; }).join('') +
      '<button type="button" class="rmu-arrow rmu-next" aria-label="next"></button>';
    nav.querySelector('.rmu-prev').addEventListener('click', function () { open(prev.key); });
    nav.querySelector('.rmu-next').addEventListener('click', function () { open(next.key); });
    var head = card.querySelector('.rm-head'); (head || card.firstChild).insertAdjacentElement('afterend', nav);
  }
  function addDepositBtn(card) {
    var r = card.querySelector('[data-rm=reason]'); if (!r) return;
    var txt = (r.textContent || '').trim(), dep = L.rm_reason_deposit && txt === String(L.rm_reason_deposit).trim();
    var ex = card.querySelector('.rmu-dep');
    if (!dep) { if (ex) ex.remove(); return; }
    if (ex) return;
    var a = d.createElement('a'); a.className = 'rmu-dep'; a.href = '/payment/deposit';
    a.textContent = (d.documentElement.getAttribute('lang') || 'bn').indexOf('en') === 0 ? 'Deposit' : 'জমা';
    r.insertAdjacentElement('afterend', a);
  }
  var obs = new MutationObserver(function () {
    var card = d.querySelector('.rm-card'); if (!card) return;
    addNav(card); addDepositBtn(card);
  });
  obs.observe(d.body, { childList: true, subtree: true, characterData: true });

  /* Winners ticker: pass [{name:'md****n', amount:2.66}, ...]; shows 3 rows, rotates every 3s. */
  var tk = null;
  RM.setWinners = function (list) {
    var old = d.querySelector('.rmu-winners'); if (old) old.remove(); clearInterval(tk);
    if (!list || !list.length) return;
    var box = d.createElement('div'); box.className = 'rmu-winners';
    box.innerHTML = '<span class="rmu-cup">\uD83C\uDFC6</span><div class="rmu-rows"></div>';
    d.body.appendChild(box);
    var rows = box.querySelector('.rmu-rows'), pos = 0;
    function paint() {
      var html = '';
      for (var k = 0; k < Math.min(3, list.length); k++) {
        var it = list[(pos + k) % list.length];
        html += '<div><span>' + esc(it.name) + '</span><b>\u09F3 ' + esc(RM.formatNumber(Number(it.amount).toFixed(2))) + '</b></div>';
      }
      rows.innerHTML = html;
    }
    paint(); tk = setInterval(function () { pos = (pos + 1) % list.length; paint(); }, 3000);
  };
  var origClose = RM.close;
  RM.close = function () { var x = d.querySelector('.rmu-winners'); if (x) x.remove(); clearInterval(tk); return origClose.apply(RM, arguments); };
})(window, document);

/* Live progress by polling (design only): while a reward modal is open, ask the server again every 5s
   through the modal's own existing refresh hook. Nothing is written; numbers always come from the server. */
(function (w, d) {
  'use strict';
  var RM = w.RewardModal; if (!RM) return;
  var t = null;
  function tick() {
    if (d.hidden || !RM.isOpen()) return;
    var ev = d.createEvent('Event'); ev.initEvent('visibilitychange', true, true);
    d.dispatchEvent(ev); // modal's own handler re-syncs from the server when the page is visible
  }
  var mo = new MutationObserver(function () {
    var open = !!d.querySelector('.rm-card');
    if (open && !t) t = setInterval(tick, 5000);
    if (!open && t) { clearInterval(t); t = null; }
  });
  mo.observe(d.body, { childList: true });
})(window, document);

/* Deposit-required card (design only): RewardModal.openDeposit({ required: 500, current: 0, title: '...' })
   Shows the ribbon, a percent bar, and a grey card "amount needed" with a "জমা" button to the existing deposit page. */
(function (w, d) {
  'use strict';
  var RM = w.RewardModal; if (!RM) return;
  var en = function () { return (d.documentElement.getAttribute('lang') || 'bn').toLowerCase().indexOf('en') === 0; };
  RM.openDeposit = function (o) {
    o = o || {};
    var req = Number(o.required) || 0, cur = Number(o.current) || 0;
    RM.open({ title: o.title || (en() ? 'Reward' : '\u09AA\u09C1\u09B0\u09B8\u09CD\u0995\u09BE\u09B0') });
    RM.setClaimVisible(false);
    RM.setBody(en() ? 'Complete the task to claim your ticket' : '\u0986\u09AA\u09A8\u09BE\u09B0 \u099F\u09BF\u0995\u09BF\u099F \u09A6\u09BE\u09AC\u09BF \u0995\u09B0\u09BE\u09B0 \u0995\u09BE\u099C\u099F\u09BF \u09B8\u09AE\u09CD\u09AA\u09C2\u09B0\u09CD\u09A3 \u0995\u09B0\u09C1\u09A8');
    RM.setProgress({ current: cur, total: req });
    var f = RM.formatNumber, pct = req > 0 ? Math.max(0, Math.min(100, cur / req * 100)) : 0;
    RM.setArt('<div class="rmu-need"><div class="rmu-need-top"><span>' +
      (en() ? 'Deposit amount \u2013 to claim the ticket \u2265 \u09F3 ' : '\u0986\u09AE\u09BE\u09A8\u09A4 \u09AA\u09B0\u09BF\u09AE\u09BE\u09A3 - \u09AF\u09C7\u09B9\u09C7\u09A4\u09C1 \u099F\u09BF\u0995\u09BF\u099F\u09C7\u09B0 \u09A6\u09BE\u09AC\u09BF \u2267 \u09F3 ') +
      '<b>' + f(req) + '</b></span><a class="rmu-need-btn" href="/payment/deposit">' + (en() ? 'Deposit' : '\u099C\u09AE\u09BE') + '</a></div>' +
      '<div class="rmu-need-bar"><i style="width:' + pct + '%"></i><u style="left:' + pct + '%"></u></div><div class="rmu-need-val">' + f(cur) + '</div>' +
      '<div class="rmu-need-ends"><span>0</span><span>' + f(req) + '</span></div></div>');
  };
})(window, document);
