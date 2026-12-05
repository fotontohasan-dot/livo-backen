// views/payment/admin-payment-methods.ejs-এর 2FA হেল্পার।
// পেজের উপরের "2FA কোড" বক্সের মান প্রতিটা নাম্বার যোগ/এডিট/চালু-বন্ধ/ডিলিট ফর্মের
// লুকানো `twofa_code` ফিল্ডে বসিয়ে দেয়, আর কোড ছাড়া সাবমিট আটকায়।
// আসল যাচাই সার্ভারে (middleware/requireAdmin2FA.js) — এটা শুধু UX।
// CSP: ইনলাইন স্ক্রিপ্ট নয়, স্ট্যাটিক ফাইল।

(function () {
  var input = document.getElementById('pm-2fa-code');
  if (!input) return;
  var missing = document.getElementById('pm-2fa-missing');

  function currentCode() {
    return String(input.value || '').trim();
  }

  function sync() {
    var code = currentCode();
    document.querySelectorAll('input[data-pm-2fa-target]').forEach(function (el) {
      el.value = code;
    });
    if (code) {
      input.classList.remove('pm-2fa-error');
      if (missing) missing.hidden = true;
    }
  }

  input.addEventListener('input', sync);
  input.addEventListener('change', sync);

  // capture-ফেজে, ui-hooks.js-এর data-confirm হ্যান্ডলারের আগে চলে — কোড না থাকলে
  // ডিলিট-নিশ্চিতকরণ মডালও খোলে না, সরাসরি কোড চাওয়া হয়।
  document.addEventListener('submit', function (e) {
    var form = e.target;
    if (!form || !form.matches || !form.matches('form[data-pm-2fa-form]')) return;
    sync();
    if (currentCode()) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    input.classList.add('pm-2fa-error');
    if (missing) missing.hidden = false;
    try { input.scrollIntoView({ behavior: 'smooth', block: 'center' }); } catch (err) { /* পুরনো ব্রাউজার */ }
    input.focus();
  }, true);

  sync();
})();
