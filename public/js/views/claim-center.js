/* Claim page countdown (display only): the seconds come from the existing reward-reset API, never the device clock. */
(function (d) {
  'use strict';
  var left = null;
  function pad(n) { return String(n).padStart(2, '0'); }
  function paint() {
    if (left == null) return;
    var t = Math.max(0, left), days = Math.floor(t / 86400), r = t % 86400;
    var txt = pad(Math.floor(r / 3600)) + ':' + pad(Math.floor(r % 3600 / 60)) + ':' + pad(r % 60);
    [].forEach.call(d.querySelectorAll('[data-cc-time]'), function (e) { e.textContent = txt; });
    var end = new Date(Date.now() + t * 1000), ds = end.getFullYear() + '.' + pad(end.getMonth() + 1) + '.' + pad(end.getDate());
    [].forEach.call(d.querySelectorAll('[data-cc-date]'), function (e) { e.textContent = ds; });
    [].forEach.call(d.querySelectorAll('.cc-days b'), function (e) { e.textContent = String(days); });
  }
  function sync() {
    fetch('/profile/api/reward-reset', { credentials: 'same-origin' }).then(function (r) { return r.json(); })
      .then(function (j) { if (j && j.ok) { left = j.secondsLeft; paint(); } }).catch(function () {});
  }
  sync();
  setInterval(function () { if (d.hidden || left == null) return; left -= 1; if (left <= 0) { left = null; sync(); } else paint(); }, 1000);
  d.addEventListener('visibilitychange', function () { if (!d.hidden) sync(); });
})(document);
