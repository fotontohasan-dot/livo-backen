/* Live reward progress: a bet on the server pushes `reward:progress`; this re-fetches the
   server numbers and repaints the open modal and any [data-live-progress] bar. No client-side maths on money. */
(function (w, d) {
  'use strict';
  var timer = null, lastAt = 0;

  function paintBars(j) {
    var nodes = d.querySelectorAll('[data-live-progress]');
    for (var i = 0; i < nodes.length; i++) {
      var key = nodes[i].getAttribute('data-live-progress');
      var p = j && j.progress && j.progress[key];
      if (!p || !(p.total > 0)) continue;
      var pct = Math.min(100, Math.floor((p.current / p.total) * 100));
      var bar = nodes[i].querySelector('i'); if (bar) bar.style.width = pct + '%';
      var txt = nodes[i].querySelector('[data-live-text]');
      if (txt) txt.textContent = (w.RewardModal ? w.RewardModal.formatNumber(p.current) + ' / ' + w.RewardModal.formatNumber(p.total) : p.current + ' / ' + p.total) + ' (' + pct + '%)';
    }
  }

  function refresh() {
    var RM = w.RewardModal;
    if (RM && RM.isOpen() && typeof RM.resync === 'function') RM.resync();
    if (d.querySelector('[data-live-progress]')) {
      fetch('/profile/api/modal/periodic?fresh=1', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
        .then(function (r) { return r.json(); })
        .then(function (j) {
          if (!j || !j.ok || !j.monthly) return;
          var n = j.monthly.nextTier;
          paintBars({ progress: { monthly: n ? { current: j.monthly.turnover, total: n.min } : { current: 1, total: 1 } } });
        }).catch(function () {});
    }
  }

  function schedule() { // coalesce rapid bets into one fetch per second
    var now = Date.now();
    clearTimeout(timer);
    timer = setTimeout(function () { lastAt = Date.now(); refresh(); }, Math.max(0, 1000 - (now - lastAt)));
  }

  function init() {
    if (typeof w.livoSocket !== 'function') return;
    var s = w.livoSocket(); if (!s) return;
    s.on('reward:progress', schedule);
    s.on('connect', schedule); // after a reconnect we may have missed events
  }
  if (d.readyState === 'loading') d.addEventListener('DOMContentLoaded', init); else init();
})(window, document);
