// অ্যাডমিন → SMS ডিপোজিট: "ফোনের অবস্থা" অংশ ১০ সেকেন্ড পরপর নতুন হয়, যাতে কেউ ফোনে অনুমতি দিলে এখানেই দেখা যায়।
(function () {
  'use strict';
  var box = document.getElementById('sms-health');
  if (!box) return;
  var busy = false;
  function load() {
    if (busy || document.hidden) return;
    busy = true;
    fetch(box.getAttribute('data-url'), { credentials: 'same-origin', redirect: 'error' })
      .then(function (r) { return r.ok ? r.text() : null; })
      .then(function (html) {
        if (!html || html.indexOf('smsh') === -1) return;
        var more = box.querySelector('details');
        var open = more && more.open;
        box.innerHTML = html;
        more = box.querySelector('details');
        if (more && open) more.open = true;
      })
      .catch(function () { /* নেট না থাকলে আগেরটাই থাকে */ })
      .then(function () { busy = false; });
  }
  setInterval(load, 10000);
  document.addEventListener('visibilitychange', load);
})();
