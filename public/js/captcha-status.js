// Cloudflare-এর যাচাই লোড না হলে বা সাড়া না দিলে সহজ বার্তা ও আবার চেষ্টার বোতাম দেখায় (views/partials/captcha-field.ejs)
(function () {
  var box = document.getElementById('captchaFailed');
  if (!box) return;
  function fail() { box.hidden = false; return true; }
  window.livoCaptchaFailed = fail;
  window.addEventListener('error', function (e) {
    if (e.target && e.target.tagName === 'SCRIPT' && /^https:\/\/challenges\.cloudflare\.com\//.test(e.target.src)) fail();
  }, true);
  setTimeout(function () { if (!window.turnstile) fail(); }, 12000);
  document.getElementById('captchaRetry').addEventListener('click', function () { window.location.reload(); });
})();
