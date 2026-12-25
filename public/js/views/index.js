var LANG_EN = (document.documentElement || {}).lang === 'en'; // সাইটের ভাষা (views/partials/head.ejs)
// views/index.ejs-এর ক্লায়েন্ট কোড: শুধু Recent Big Wins। গেম গ্রিড/ফিল্টার এখন সম্পূর্ণ সার্ভার-সাইডে।
// docs/CSP.md ধাপ ৩। সার্ভার-সাইড মান JSON ডেটা ব্লক থেকে আসে।

(function(){

  // ---- প্রথম ইনলাইন ব্লক (আগের ব্যাচে সরানো) ----
  (function () {
    var box = document.getElementById('winsContainer');
    var state = document.getElementById('winsState');
    if (!box || !state) return;

    function esc(v) {
      return String(v == null ? '' : v).replace(/[&<>"']/g, function (c) {
        return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c];
      });
    }

    function money(n) {
      return '৳ ' + Number(n).toLocaleString('en-US', { maximumFractionDigits: 2 });
    }

    fetch('/games/api/recent-wins', { headers: { 'Accept': 'application/json' } })
      .then(function (r) { return r.json(); })
      .then(function (data) {
        var wins = (data && data.wins) || [];
        if (!wins.length) {
          // কোনো বানানো ডেটা নয় — সত্যিকারের খালি অবস্থা
          state.textContent = (LANG_EN ? 'No big wins yet. Be the first!' : 'এখনো কোনো বড় জয় নেই। প্রথম হোন!');
          return;
        }
        box.innerHTML = wins.map(function (w) {
          return '<div class="win-item">'
            + '<div><span>' + esc(w.user) + '</span><br>'
            + '<span class="game-name">' + esc(w.game) + '</span></div>'
            + '<div class="win-amount">' + money(w.amount) + '</div>'
            + '</div>';
        }).join('');
      })
      .catch(function () {
        state.textContent = (LANG_EN ? 'Could not load recent wins.' : 'সাম্প্রতিক জয় লোড করা যায়নি।');
      });
  })();
})();

// গেম থেকে ফিরলে ঠিক আগের জায়গায় ফেরা: গেম-কার্ডে চাপার মুহূর্তে এই পাতার ঠিকানা আর স্ক্রল-অবস্থান
// sessionStorage-এ রাখা হয়; একই ঠিকানায় ফিরলে (ব্যাক বাটন বা প্রোভাইডারের ফেরত-লিংক) সেই অবস্থানে স্ক্রল।
(function () {
  var KEY = 'bet420:lobbyScroll';
  var here = location.pathname + location.search;
  try {
    var saved = JSON.parse(sessionStorage.getItem(KEY) || 'null');
    if (saved && saved.u === here && saved.y > 0) {
      if ('scrollRestoration' in history) history.scrollRestoration = 'manual';
      var go = function () { window.scrollTo(0, saved.y); };
      go();
      window.addEventListener('load', go);
      setTimeout(go, 300);
    }
  } catch (e) { /* storage বন্ধ থাকলে স্বাভাবিক আচরণ */ }
  document.addEventListener('click', function (e) {
    var a = e.target && e.target.closest ? e.target.closest('a.cs-card') : null;
    if (!a) return;
    try { sessionStorage.setItem(KEY, JSON.stringify({ u: here, y: Math.round(window.scrollY || 0) })); } catch (err) { /* ignore */ }
  }, true);
})();
