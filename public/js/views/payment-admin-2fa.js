// views/payment/admin-payment-methods.ejs-এর 2FA হেল্পার।
// কোডের ঘর বাটনের পাশেই: যোগ করার ফর্মে "যোগ" বাটনের পাশে (সরাসরি twofa_code নামে যায়),
// আর প্রতিটা নাম্বারের সারিতে একটা ঘর — সাবমিটের সময় সেই সারির ফর্মের লুকানো
// `twofa_code` ফিল্ডে বসে। কোড ছাড়া সাবমিট আটকায়।
// আসল যাচাই সার্ভারে (middleware/requireAdmin2FA.js) — এটা শুধু UX।
// CSP: ইনলাইন স্ক্রিপ্ট নয়, স্ট্যাটিক ফাইল।

(function () {
  var missing = document.getElementById('pm-2fa-missing');

  function sourceFor(form) {
    var own = form.querySelector('[data-pm-2fa-input]');
    if (own) return own;
    var row = form.closest('tr');
    // আপডেট ফর্ম টেবিলের কয়েকটা ঘর জুড়ে থাকে — সারিটা নিজের ফর্ম-ঘর থেকে খোঁজা হয়
    if (!row) {
      var btn = form.querySelector('button[type="submit"]') ||
        Array.prototype.find.call(form.elements || [], function (el) { return el.type === 'submit'; });
      row = btn && btn.closest ? btn.closest('tr') : null;
    }
    return row ? row.querySelector('[data-pm-2fa-row]') : null;
  }

  // capture-ফেজে, ui-hooks.js-এর data-confirm হ্যান্ডলারের আগে চলে — কোড না থাকলে
  // ডিলিট-নিশ্চিতকরণ মডালও খোলে না, সরাসরি কোড চাওয়া হয়।
  document.addEventListener('submit', function (e) {
    var form = e.target;
    if (!form || !form.matches || !form.matches('form[data-pm-2fa-form]')) return;
    var src = sourceFor(form);
    var code = src ? String(src.value || '').trim() : '';
    Array.prototype.forEach.call(form.elements || [], function (el) {
      if (el.hasAttribute && el.hasAttribute('data-pm-2fa-target')) el.value = code;
    });
    if (code) { if (src) src.classList.remove('pm-2fa-error'); return; }
    e.preventDefault();
    e.stopImmediatePropagation();
    if (missing) missing.hidden = false;
    if (src) {
      src.classList.add('pm-2fa-error');
      try { src.scrollIntoView({ behavior: 'smooth', block: 'center' }); } catch (err) { /* পুরনো ব্রাউজার */ }
      src.focus();
    }
  }, true);

  document.addEventListener('input', function (e) {
    var el = e.target;
    if (el && el.classList && el.classList.contains('pm-2fa-input') && String(el.value || '').trim()) {
      el.classList.remove('pm-2fa-error');
      if (missing) missing.hidden = true;
    }
  });
})();
