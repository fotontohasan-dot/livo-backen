// views/partials/home-popups.ejs-এর আচরণ: বড় পপ-আপগুলো বন্ধ হলে আগে উপরের বার্তা, ১ সেকেন্ড পরে নিচের অ্যাপ
// পপ-আপ আসে; প্রতিটা ২ সেকেন্ড পরে নিজে চলে যায়। অ্যাপ থেকে প্রথমবার ঢুকলে সার্ভারকে জানায় (বোনাস সার্ভার ঠিক করে)।
(function () {
  'use strict';
  var SHOW_MS = 2000;
  var APP_AFTER_MS = 1000;
  var doc = document;
  var cfg = {};
  try { cfg = JSON.parse(doc.getElementById('homePopupsConfig').textContent) || {}; } catch (e) { cfg = {}; }
  var msg = doc.getElementById('msgPop');
  var app = doc.getElementById('appPop');
  var dim = doc.getElementById('appPopDim');
  var standalone = window.navigator.standalone === true;
  if (standalone) app = null; // iPhone-এর Home Screen অ্যাপ থেকেই খোলা

  function hide(el) { if (!el) return; el.classList.remove('is-on'); if (el === app && dim) dim.classList.remove('is-on'); }
  function show(el) {
    el.classList.add('is-on');
    if (el === app && dim) dim.classList.add('is-on');
    clearTimeout(el.hpTimer);
    el.hpTimer = setTimeout(function () { hide(el); }, SHOW_MS);
  }
  doc.addEventListener('click', function (e) {
    var x = e.target.closest && e.target.closest('[data-hp-close]');
    if (x) hide(x.closest('.hp'));
    else if (e.target === dim) hide(app);
  });

  // অ্যাপে "ঢোকা" মানে নতুন করে খোলা, রিফ্রেশ বা লগইন; গেম থেকে হোমে ফিরে আসা নয়
  function entering() {
    var nav = (window.performance && performance.getEntriesByType && performance.getEntriesByType('navigation')[0]) || {};
    if (nav.type === 'reload') return true;
    var ref = doc.referrer;
    if (nav.type === 'back_forward') return false;
    return !ref || ref.indexOf(window.location.origin + '/') !== 0 || /\/(login|register|registration)\b/.test(ref);
  }
  function busy() {
    if (window.bkPopupBusy) return true;
    return ['lpPopup', 'bet420AnnouncePopupOverlay'].some(function (id) {
      var el = doc.getElementById(id);
      return !!el && window.getComputedStyle(el).display !== 'none';
    });
  }
  function whenFree(fn) {
    if (!busy() && !doc.hidden) return fn();
    setTimeout(function () { whenFree(fn); }, 300);
  }

  if (entering()) setTimeout(function () {
    whenFree(function () {
      if (msg && msg.hasAttribute('data-ready')) show(msg);
      if (app) setTimeout(function () { show(app); }, APP_AFTER_MS);
    });
  }, 600);

  if (cfg.claim && (cfg.inApp || standalone)) {
    window.fetch('/app/installed', { method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/json', Accept: 'application/json' }, body: JSON.stringify({ standalone: standalone }) })
      .then(function (r) { return r.json(); })
      .then(function (d) {
        if (!d || !d.success || !(d.bonus > 0)) return;
        doc.querySelectorAll('.js-balance').forEach(function (n) { n.textContent = Number(d.newBalance).toLocaleString(); });
        setTimeout(function () {
          whenFree(function () {
            doc.getElementById('msgPopText').textContent = String(cfg.bonusDone).replace('{amount}', d.bonus);
            show(msg);
          });
        }, 3200); // উপরের বার্তাটা আগে চলে যাক
      })
      .catch(function () { /* পরের বার আবার */ });
  }
})();
