// views/admin/user-detail.ejs — ব্যালেন্স সমন্বয়/ফ্রি বেটের নিশ্চিতকরণে পরিমাণ দেখানো।
// ফর্মে data-confirm আছে (ui-hooks.js → AdminUI মডাল); এখানে শুধু লেখা পরিমাণটা
// data-confirm-amount-এ তুলে দেওয়া হয়, যাতে মডালে ইউজারের নাম আর পরিমাণ দুটোই আসে।
(function () {
  'use strict';
  document.querySelectorAll('form[data-aud-balance]').forEach(function (form) {
    var input = form.querySelector('input[name="amount"]');
    if (!input) return;
    function sync() { form.setAttribute('data-confirm-amount', input.value || ''); }
    input.addEventListener('input', sync);
    sync();
  });
})();
