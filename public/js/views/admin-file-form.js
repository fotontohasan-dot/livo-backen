// ফাইলসহ অ্যাডমিন ফর্ম (form[data-file-form])। multipart বডির ভেতরের _csrf সার্ভার আগে পড়তে পারে না,
// তাই fetch দিয়ে পাঠানো হয় (csrf-inject.js হেডারে টোকেন বসায়); সার্ভার JSON-এ বলে দেয় কোন পাতায় যেতে হবে।
(function () {
  document.addEventListener('submit', function (e) {
    var form = e.target;
    if (!form || !form.matches || !form.matches('form[data-file-form]') || e.defaultPrevented) return;
    e.preventDefault();
    var btn = form.querySelector('button[type="submit"]');
    if (btn) btn.disabled = true;
    var go = function (url) { window.location.href = url || window.location.pathname; };
    window.fetch(form.getAttribute('action'), {
      method: 'POST', credentials: 'same-origin', body: new FormData(form),
      headers: { 'X-Requested-With': 'XMLHttpRequest', Accept: 'application/json' }
    })
      .then(function (r) { return r.json(); })
      .then(function (d) {
        // 2FA অনেকক্ষণ আগে হয়েছে: আগে নিশ্চিত, তারপর এই পাতায় ফেরা
        if (d && d.code === 'STEP_UP_REQUIRED' && /^\/(?![/\\])/.test(d.confirmUrl || '')) return go(d.confirmUrl + '?next=' + encodeURIComponent(window.location.pathname));
        go(d && typeof d.redirect === 'string' && /^\/(?![/\\])/.test(d.redirect) ? d.redirect : '');
      })
      .catch(function () { go(''); });
  });
})();
