// public/js/reward-badges.js
// ক্লেইম-যোগ্য পুরস্কারের মোট সংখ্যার ছোট লাল ব্যাজ (সদস্য সেন্টারের "আমার পুরস্কার" টাইল ও নিচের "প্রোফাইল" আইকন)।
// DOM কনট্র্যাক্ট: যেকোনো এলিমেন্টে data-reward-total থাকলে সংখ্যা দেখাবে; ০ হলে লুকাবে।
// হালনাগাদ: বিদ্যমান socket ইভেন্ট (badges:refresh / notification) থাকলে তাতে, নইলে ৩০ সেকেন্ডে পোলিং
// (ট্যাব লুকানো থাকলে পোলিং বন্ধ)। শুধু লগইন ইউজারের পেজে লোড হয় (views/partials/head.ejs)।
(function () {
  'use strict';
  var POLL_MS = 30000;
  var timer = null;

  function setBadge(el, n) {
    if (n <= 0) { el.textContent = ''; el.style.display = 'none'; el.removeAttribute('data-count'); return; }
    el.textContent = n > 99 ? '99+' : String(n);
    el.style.display = '';
    el.setAttribute('data-count', String(n));
  }

  function apply(total) {
    var nodes = document.querySelectorAll('[data-reward-total]');
    for (var i = 0; i < nodes.length; i++) setBadge(nodes[i], Number(total) || 0);
  }

  // আমার পুরস্কারের চারটা ঘর: data-reward-sum="luckyWheel,goldenEgg" → ওই কয়টার যোগফল
  function applySums(items) {
    var nodes = document.querySelectorAll('[data-reward-sum]');
    for (var i = 0; i < nodes.length; i++) {
      var n = nodes[i].getAttribute('data-reward-sum').split(',').reduce(function (a, k) { return a + (Number(items[k]) || 0); }, 0);
      nodes[i].hidden = n <= 0;
      nodes[i].textContent = n > 0 ? (n > 99 ? '99+' : String(n)) : '';
    }
  }

  function fetchBadges() {
    fetch('/profile/reward-badges', { credentials: 'same-origin', headers: { Accept: 'application/json' } })
      .then(function (res) { return res.ok ? res.json() : null; })
      .then(function (d) { if (d && d.ok) { apply(d.total); applySums(d.items || {}); } })
      .catch(function () { /* নীরবে ব্যর্থ — পরের হালনাগাদে ঠিক হবে */ });
  }

  function startPolling() {
    if (timer || document.visibilityState === 'hidden') return;
    timer = setInterval(fetchBadges, POLL_MS);
  }
  function stopPolling() { if (timer) { clearInterval(timer); timer = null; } }

  function init() {
    if (!document.querySelector('[data-reward-total]')) return;
    fetchBadges();

    // কিছু ক্লেম করলে সংখ্যাটা সঙ্গে সঙ্গে কমে
    var send = window.fetch;
    window.fetch = function (input, init) {
      var p = send.apply(this, arguments);
      var url = String((input && input.url) || input || '');
      if (init && String(init.method).toUpperCase() === 'POST' && /\/(claim|spin|scratch|redeem)\b/.test(url)) p.then(function () { setTimeout(fetchBadges, 400); }, function () {});
      return p;
    };

    if (typeof window.io === 'function' && typeof window.livoSocket === 'function') {
      var socket = window.livoSocket();
      socket.on('connect', fetchBadges);
      socket.on('badges:refresh', fetchBadges);
      socket.on('badges:update', fetchBadges);
      socket.on('notification', fetchBadges);
      return;
    }

    startPolling();
    document.addEventListener('visibilitychange', function () {
      if (document.visibilityState === 'hidden') stopPolling();
      else { fetchBadges(); startPolling(); }
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
  else init();
})();
